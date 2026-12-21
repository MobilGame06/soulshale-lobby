//! The server navigator: a compass that lists the proxy's servers with live player counts.

use std::collections::HashMap;

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::lang::{Lang, Msg, lang_of, text};
use crate::proxy::{self, Reply};
use crate::spawn;
use crate::state::{Lobby, lock, player_id};

const ROWS: u32 = 6;
const SLOTS: usize = (ROWS * 9) as usize;
const MENU_TYPE: &str = "minecraft:generic_9x6";
/// Every slot of the menu is a button or filler: no click or drag changes it.
const LOCKED: LockedSlots = LockedSlots::top(ROWS * 9);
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

fn is_navigator(flags: u32, menu_type: &str) -> bool {
    flags & abi::events::menu_flag::PLUGIN != 0 && menu_type == MENU_TYPE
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
fn server_item(lobby: &Lobby, lang: Lang, server: &str, count: Option<i32>) -> Result<ItemStack> {
    let here = lock(&lobby.network).current.as_deref() == Some(server);
    let language = if lang == Lang::De { "de" } else { "en" };
    let mut lore = Vec::new();
    if let Some(description) = lobby.settings.server_description(server, language) {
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
        .name(Text::mini(&format!("<yellow>{server}")))
        .lore(lore)
        .glint(here);
    ItemStack::of(&icon_for(lobby, server), 1)?.with(&meta)
}

/// Asks the proxy for what the navigator shows.
pub fn request(lobby: &Lobby, player: Uuid) -> Result<()> {
    lock(&lobby.pending).insert(player_id(player));
    let p = Player::new(player);
    if lock(&lobby.network).current.is_none() {
        p.plugin_message(proxy::CHANNEL, &proxy::get_server())?;
    }
    p.plugin_message(proxy::CHANNEL, &proxy::get_servers())
}

/// Opens the navigator for a player and asks for the player counts.
fn open(lobby: &Lobby, player: Uuid, servers: &[&str]) -> Result<()> {
    let lang = lang_of(lobby, player);
    let filler = ItemStack::of("minecraft:gray_stained_glass_pane", 1)?
        .with(&ItemMeta::new().name(Text::plain(" ")).hide_tooltip())?;
    let mut menu = Menu::chest(ROWS, text(lang, Msg::NavigatorTitle, &[]));
    for slot in 0..ROWS * 9 {
        menu = menu.set(slot, filler.try_clone()?);
    }
    let mut slots = HashMap::new();
    for (index, name) in servers.iter().take(SLOTS).enumerate() {
        let count = lock(&lobby.network).players.get(*name).copied();
        let slot = u32::try_from(index).unwrap_or(0);
        menu = menu.set(slot, server_item(lobby, lang, name, count)?);
        slots.insert(i32::try_from(index).unwrap_or(0), (*name).to_owned());
    }
    lock(&lobby.menus).insert(player_id(player), slots);
    let names: Vec<String> = servers
        .iter()
        .take(SLOTS)
        .map(|name| (*name).to_owned())
        .collect();
    // The answer of the proxy arrives from the network: the menu opens on the player's owner.
    spawn::on_player(player, move |ctx| {
        let p = ctx.player(player);
        p.open(&menu)?;
        let pos = p.entity().location()?.pos;
        p.player()
            .sound("minecraft:block.chest.open", 0, pos, 1.0, 1.0)?;
        for name in &names {
            p.player()
                .plugin_message(proxy::CHANNEL, &proxy::player_count(name))?;
        }
        Ok(())
    })
}

/// A player count arrived: remember it and refresh the buttons of open navigators.
fn show_count(lobby: &Lobby, player: Uuid, server: &str, count: i32) -> Result<()> {
    lock(&lobby.network)
        .players
        .insert(server.to_owned(), count);
    let slot = lock(&lobby.menus)
        .get(&player_id(player))
        .and_then(|slots| {
            slots
                .iter()
                .find(|(_, name)| name.as_str() == server)
                .map(|(slot, _)| *slot)
        });
    let Some(slot) = slot else { return Ok(()) };
    let item = server_item(lobby, lang_of(lobby, player), server, Some(count))?;
    let slot = u32::try_from(slot).unwrap_or(0);
    // The player may have closed the menu meanwhile: nothing to refresh then.
    spawn::on_player(player, move |ctx| {
        let _ = ctx.player(player).menu().set_slot(slot, &item);
        Ok(())
    })
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // Right click with the compass.
    load.on::<event::PlayerInteract>().handle(|lobby, _, e| {
        let item = e.item();
        if item.is_empty() || item.kind()? != lobby.compass {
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
                    if lock(&lobby.pending).remove(&player_id(e.player())) {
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

    // The menu is locked; a click on a server connects to it.
    load.on::<event::InventoryDrag>().handle(|_, _, e| {
        if is_navigator(e.flags(), e.menu_type()) {
            LOCKED.guard_drag(e);
        }
        Ok(())
    })?;
    load.on::<event::InventoryClick>().handle(|lobby, ctx, e| {
        if !is_navigator(e.flags(), e.menu_type()) {
            return Ok(());
        }
        LOCKED.guard_click(e);
        let server = lock(&lobby.menus)
            .get(&player_id(e.player()))
            .and_then(|slots| slots.get(&e.slot()).cloned());
        let Some(server) = server else { return Ok(()) };
        connect(lobby, e.player(), &server)?;
        // The click runs on the player's owner, so the menu and the sound are fine here.
        let p = ctx.player(e.player());
        let pos = p.entity().location()?.pos;
        p.player()
            .sound("minecraft:ui.button.click", 0, pos, 1.0, 1.2)?;
        p.close_menu()
    })?;
    Ok(())
}

/// Tells a player and sends it to a server. Needs no context, so commands can call it.
pub fn connect(lobby: &Lobby, player: Uuid, server: &str) -> Result<()> {
    let p = Player::new(player);
    p.send(text(lang_of(lobby, player), Msg::Joining, &[server]))?;
    p.plugin_message(proxy::CHANNEL, &proxy::connect(server))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_type_matches_the_rows() {
        assert_eq!(MENU_TYPE, format!("minecraft:generic_9x{ROWS}"));
        assert_eq!(SLOTS, 54);
    }
}
