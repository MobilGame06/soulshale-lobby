//! The server navigator: a compass that lists the proxy's servers with live player counts.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::lang::{Lang, Msg, lang_of, text};
use crate::proxy::{self, Reply};
use crate::spawn;
use crate::state::{Lobby, lock, player_id};

/// Servers per row: the outer columns stay a border.
const PER_ROW: usize = 7;
const MIN_ROWS: u32 = 3;
const MAX_ROWS: u32 = 6;
/// What fits in the largest menu: its inner rows.
const MAX_SERVERS: usize = PER_ROW * (MAX_ROWS as usize - 2);
/// How often a player may open the menu, and how often it may connect.
const OPEN_COOLDOWN: Duration = Duration::from_millis(500);
const CONNECT_COOLDOWN: Duration = Duration::from_secs(2);
/// Ticks to wait for the proxy's list before telling the player it is silent.
const ANSWER_TIMEOUT: u64 = 60;
const MENU_PREFIX: &str = "minecraft:generic_9x";
/// Icons of servers without one in the config; picked by name, so a server keeps its icon.
const ICONS: &[&str] = &[
    "minecraft:diamond_sword",
    "minecraft:iron_sword",
    "minecraft:golden_sword",
    "minecraft:bow",
    "minecraft:potion",
    "minecraft:enchanted_book",
    "minecraft:ender_pearl",
    "minecraft:diamond",
    "minecraft:gold_ingot",
    "minecraft:emerald",
    "minecraft:cooked_beef",
    "minecraft:golden_apple",
    "minecraft:cookie",
    "minecraft:grass_block",
    "minecraft:iron_pickaxe",
    "minecraft:clock",
];

/// The rows of a navigator menu type, if it is one.
fn rows_of(menu_type: &str) -> Option<u32> {
    let rows: u32 = menu_type.strip_prefix(MENU_PREFIX)?.parse().ok()?;
    (MIN_ROWS..=MAX_ROWS).contains(&rows).then_some(rows)
}

fn is_navigator(flags: u32, menu_type: &str) -> bool {
    flags & abi::events::menu_flag::PLUGIN != 0 && rows_of(menu_type).is_some()
}

/// Every slot of the menu is a button or filler: no click or drag changes it.
fn locked(menu_type: &str) -> LockedSlots {
    LockedSlots::top(rows_of(menu_type).unwrap_or(MAX_ROWS) * 9)
}

/// The menu size for `count` servers and the slot of each: a border around centered rows.
fn layout(count: usize) -> (u32, Vec<u32>) {
    let count = count.min(MAX_SERVERS);
    let inner = count.div_ceil(PER_ROW).max(1);
    let rows = u32::try_from(inner).unwrap_or(MAX_ROWS - 2) + 2;
    let mut slots = Vec::with_capacity(count);
    for row in 0..inner {
        let in_row = (count - row * PER_ROW).min(PER_ROW);
        let start = 1 + (PER_ROW - in_row) / 2;
        for column in 0..in_row {
            let slot = (row + 1) * 9 + start + column;
            slots.push(u32::try_from(slot).unwrap_or(0));
        }
    }
    (rows.clamp(MIN_ROWS, MAX_ROWS), slots)
}

/// The icon of a server: the configured one, else a stable pick; the lobby is a compass.
fn icon_for(lobby: &Lobby, server: &str) -> String {
    if let Some(icon) = lobby.settings.server_icon(server) {
        return icon;
    }
    if server.eq_ignore_ascii_case("lobby") {
        return "minecraft:compass".to_owned();
    }
    let hash = server.bytes().fold(7usize, |h, b| {
        h.wrapping_mul(31).wrapping_add(usize::from(b))
    });
    ICONS[hash % ICONS.len()].to_owned()
}

/// The button of a server; `count` is `None` until the proxy has answered.
fn server_item(
    lobby: &Lobby,
    player: Uuid,
    lang: Lang,
    server: &str,
    count: Option<i32>,
) -> Result<ItemStack> {
    let here = lock(&lobby.network).current.as_deref() == Some(server);
    let language = if lang == Lang::De { "de" } else { "en" };
    let mut lore = Vec::new();
    if let Some(description) = lobby.settings.server_description(server, language) {
        let description = lobby.resolve(player, &description);
        lore.push(Text::mini(&format!("<gray>{description}")));
        lore.push(Text::plain(""));
    }
    let players = count.map_or_else(|| "...".to_owned(), |n| n.to_string());
    lore.push(text(lang, Msg::Players, &[&players]));
    lore.push(Text::plain(""));
    lore.push(text(
        lang,
        if here {
            Msg::YouAreHere
        } else {
            Msg::ClickToJoin
        },
        &[],
    ));
    let meta = ItemMeta::new()
        .name(Text::mini(
            &lobby.resolve(player, &lobby.settings.server_name(server)),
        ))
        .lore(lore)
        .glint(here);
    ItemStack::of(&icon_for(lobby, server), 1)?.with(&meta)
}

/// Asks the proxy for what the navigator shows.
pub fn request(lobby: &Lobby, player: Uuid) -> Result<()> {
    if !lobby.throttle(player, "open", OPEN_COOLDOWN) {
        return Ok(());
    }
    let request = lobby.requests.fetch_add(1, Ordering::Relaxed);
    lock(&lobby.pending).insert(player_id(player), request);
    // Without a proxy nobody answers: tell the player instead of staying silent.
    let (pending, lang) = (Arc::clone(&lobby.pending), lang_of(lobby, player));
    scheduler::run_on(
        scheduler::owner_of_entity(player)?,
        ANSWER_TIMEOUT,
        move |_| {
            // Only this request's own timeout counts: a newer request of the player (or of a
            // player that left and came back) has its own.
            let mut waiting = lock(&pending);
            if waiting.get(&player_id(player)) == Some(&request) {
                waiting.remove(&player_id(player));
                drop(waiting);
                Player::new(player).send(text(lang, Msg::NoAnswer, &[]))?;
            }
            Ok(())
        },
    )?;
    let p = Player::new(player);
    if lock(&lobby.network).current.is_none() {
        p.plugin_message(proxy::CHANNEL, &proxy::get_server())?;
    }
    p.plugin_message(proxy::CHANNEL, &proxy::get_servers())
}

/// Opens the navigator for a player and asks for the player counts.
fn open(lobby: &Lobby, player: Uuid, servers: &[&str]) -> Result<()> {
    let lang = lang_of(lobby, player);
    // A hand-made list replaces the proxy's; its servers need not be in the proxy's answer.
    let custom = lobby.settings.custom_servers();
    let servers: Vec<&str> = match &custom {
        Some(list) => list.iter().map(String::as_str).collect(),
        None => servers.to_vec(),
    };
    let servers = &servers[..servers.len().min(MAX_SERVERS)];
    // The proxy's answer can arrive after the player left.
    if !lobby.is_player(player) {
        return Ok(());
    }
    if servers.is_empty() {
        return Player::new(player).send(text(lang, Msg::NoServers, &[]));
    }
    let (rows, positions) = layout(servers.len());
    let effects = lobby.settings.effects_enabled();
    let filler = ItemStack::of("minecraft:gray_stained_glass_pane", 1)?
        .with(&ItemMeta::new().name(Text::plain(" ")).hide_tooltip())?;
    let mut menu = Menu::chest(rows, text(lang, Msg::NavigatorTitle, &[]));
    for slot in 0..rows * 9 {
        menu = menu.set(slot, filler.try_clone()?);
    }
    let mut slots = HashMap::new();
    for (slot, name) in positions.iter().zip(servers) {
        let count = lock(&lobby.network).players.get(*name).copied();
        menu = menu.set(*slot, server_item(lobby, player, lang, name, count)?);
        slots.insert(i32::try_from(*slot).unwrap_or(0), (*name).to_owned());
    }
    let menus = Arc::clone(&lobby.menus);
    let names: Vec<String> = servers.iter().map(|name| (*name).to_owned()).collect();
    // The answer of the proxy arrives from the network: the menu opens on the player's owner.
    spawn::on_player(player, move |ctx| {
        let p = ctx.player(player);
        // A player that left meanwhile has nothing to open: not an error.
        if p.open(&menu).is_err() {
            return Ok(());
        }
        // After opening: the close of a navigator that was open before must not drop these.
        lock(&menus).insert(player_id(player), slots);
        if effects {
            let pos = p.entity().location()?.pos;
            p.player()
                .sound("minecraft:block.chest.open", 0, pos, 1.0, 1.0)?;
        }
        for name in &names {
            p.player()
                .plugin_message(proxy::CHANNEL, &proxy::player_count(name))?;
        }
        Ok(())
    })
}

/// A player count arrived: remember it and refresh the buttons of open navigators.
fn show_count(lobby: &Lobby, player: Uuid, server: &str, count: i32) -> Result<()> {
    if !remember_count(&mut lock(&lobby.network).players, server, count) {
        return Ok(());
    }
    let slot = lock(&lobby.menus)
        .get(&player_id(player))
        .and_then(|slots| {
            slots
                .iter()
                .find(|(_, name)| name.as_str() == server)
                .map(|(slot, _)| *slot)
        });
    let Some(slot) = slot else { return Ok(()) };
    let item = server_item(lobby, player, lang_of(lobby, player), server, Some(count))?;
    let slot = u32::try_from(slot).unwrap_or(0);
    // The player may have closed the menu meanwhile: nothing to refresh then.
    spawn::on_player(player, move |ctx| {
        let _ = ctx.player(player).menu().set_slot(slot, &item);
        Ok(())
    })
}

/// The most servers whose player count is remembered, and the longest name taken.
const MAX_COUNTS: usize = 256;
const MAX_NAME: usize = 64;

/// Remembers a player count; `false` for a name or a count that cannot be a real server's, so
/// the map cannot grow without bound from bad frames.
fn remember_count(players: &mut HashMap<String, i32>, server: &str, count: i32) -> bool {
    if server.is_empty() || server.len() > MAX_NAME || count < 0 {
        return false;
    }
    if players.len() >= MAX_COUNTS && !players.contains_key(server) {
        return false;
    }
    players.insert(server.to_owned(), count);
    true
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // Right click with the compass. Using an item on a block also opens containers, doors and
    // the like: that is refused here too, so the compass and the protection cannot disagree.
    load.on::<event::PlayerInteract>().handle(|lobby, _, e| {
        let action = e.action();
        let on_block = action == abi::events::interact::USE_ON_BLOCK;
        if !on_block && action != abi::events::interact::USE_ITEM {
            return Ok(());
        }
        if on_block && !(lobby.settings.creative_build() && lobby.is_creative(e.player())) {
            e.cancel();
        }
        let item = e.item();
        if item.is_empty() || !item.kind().is_ok_and(|kind| kind == lobby.compass) {
            return Ok(());
        }
        request(lobby, e.player())
    })?;

    // The proxy's answers.
    load.on::<event::PlayerPluginMessage>()
        .handle(|lobby, _, e| {
            if !proxy::is_proxy_channel(e.channel()) {
                return Ok(());
            }
            match proxy::parse(e.data()) {
                Some(Reply::Server(name)) => lock(&lobby.network).current = Some(name.to_owned()),
                Some(Reply::Servers(servers)) => {
                    lock(&lobby.network).servers =
                        servers.iter().map(|s| (*s).to_owned()).collect();
                    if lock(&lobby.pending)
                        .remove(&player_id(e.player()))
                        .is_some()
                    {
                        open(lobby, e.player(), &servers)?;
                    }
                }
                Some(Reply::PlayerCount { server, count }) => {
                    show_count(lobby, e.player(), server, count)?
                }
                None => {}
            }
            Ok(())
        })?;

    // A closed navigator no longer receives count updates (they would hit the next menu).
    // A menu closed because its player left fires this before `PlayerLeave`: the handler only
    // forgets plugin state and calls nothing on the player, and `forget` is safe to run twice.
    load.on::<event::InventoryClose>().handle(|lobby, _, e| {
        if is_navigator(e.flags(), e.menu_type()) {
            lock(&lobby.menus).remove(&player_id(e.player()));
        }
        Ok(())
    })?;

    // The menu is locked; a click on a server connects to it.
    load.on::<event::InventoryDrag>().handle(|_, _, e| {
        if is_navigator(e.flags(), e.menu_type()) {
            locked(e.menu_type()).guard_drag(e);
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::InventoryClick>().handle(|lobby, ctx, e| {
        if !is_navigator(e.flags(), e.menu_type()) {
            return Ok(());
        }
        // Nothing in the menu or the inventory below it moves.
        locked(e.menu_type()).guard_click(e);
        e.cancel();
        let server = lock(&lobby.menus)
            .get(&player_id(e.player()))
            .and_then(|slots| slots.get(&e.slot()).cloned());
        let Some(server) = server else { return Ok(()) };
        connect(lobby, e.player(), &server)?;
        // The click runs on the player's owner, so the menu and the sound are fine here.
        let p = ctx.player(e.player());
        if lobby.settings.effects_enabled() {
            let pos = p.entity().location()?.pos;
            p.player()
                .sound("minecraft:ui.button.click", 0, pos, 1.0, 1.2)?;
        }
        p.close_menu()
    })?;
    Ok(())
}

/// Makes a text safe to put into a MiniMessage template: no tag in it takes effect.
fn escape_mini(text: &str) -> String {
    text.replace('\\', "\\\\").replace('<', "\\<")
}

/// Tells a player and sends it to a server. Needs no context, so commands can call it.
pub fn connect(lobby: &Lobby, player: Uuid, server: &str) -> Result<()> {
    let p = Player::new(player);
    let lang = lang_of(lobby, player);
    let here = lock(&lobby.network).current.clone();
    if here.is_some_and(|current| current.eq_ignore_ascii_case(server)) {
        return p.send(text(lang, Msg::AlreadyHere, &[]));
    }
    if !lobby.throttle(player, "connect", CONNECT_COOLDOWN) {
        return Ok(());
    }
    p.send(text(lang, Msg::Joining, &[&escape_mini(server)]))?;
    p.plugin_message(proxy::CHANNEL, &proxy::connect(server))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_size_follows_the_server_count() {
        assert_eq!(layout(1).0, 3);
        assert_eq!(layout(7).0, 3);
        assert_eq!(layout(8).0, 4);
        assert_eq!(layout(21).0, 5);
        assert_eq!(layout(22).0, 6);
        assert_eq!(layout(99), layout(MAX_SERVERS));
    }

    #[test]
    fn servers_are_centered_inside_the_border() {
        assert_eq!(layout(1).1, vec![13]);
        assert_eq!(layout(3).1, vec![12, 13, 14]);
        assert_eq!(layout(7).1, (10..17).collect::<Vec<_>>());
        let (rows, slots) = layout(MAX_SERVERS);
        assert!(
            slots
                .iter()
                .all(|s| s % 9 != 0 && s % 9 != 8 && *s < rows * 9 - 9)
        );
    }

    #[test]
    fn counts_are_bounded() {
        let mut players = HashMap::new();
        assert!(remember_count(&mut players, "paper", 3));
        assert!(!remember_count(&mut players, "", 3));
        assert!(!remember_count(&mut players, "paper", -1));
        assert!(!remember_count(&mut players, &"x".repeat(MAX_NAME + 1), 1));
        for i in 0..MAX_COUNTS {
            remember_count(&mut players, &format!("s{i}"), 1);
        }
        assert_eq!(players.len(), MAX_COUNTS);
        assert!(!remember_count(&mut players, "new", 1));
        assert!(remember_count(&mut players, "paper", 9));
        assert_eq!(players["paper"], 9);
    }

    #[test]
    fn server_names_cannot_inject_tags() {
        assert_eq!(escape_mini("a<b>"), "a\\<b>");
        assert_eq!(escape_mini("plain"), "plain");
    }

    #[test]
    fn only_navigator_menu_types_are_recognized() {
        assert_eq!(rows_of("minecraft:generic_9x4"), Some(4));
        assert_eq!(rows_of("minecraft:generic_9x1"), None);
        assert_eq!(rows_of("minecraft:hopper"), None);
    }
}
