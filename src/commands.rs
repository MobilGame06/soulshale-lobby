//! Commands: `/hub`, `/lobby`, `/navigator`, `/server <name>`, `/setlobby` and `/lobbyreload`.
//!
//! Every command has a permission node, so a permission plugin can take any of them away.

use soulshale_plugin::Invocation;
use soulshale_plugin::prelude::*;

use crate::lang::{Lang, Msg, lang_of, text};
use crate::navigator;
use crate::settings::sane_place;
use crate::spawn;
use crate::state::{Lobby, lock};

const HUB: &str = "soulshale-lobby.hub";
const NAVIGATOR: &str = "soulshale-lobby.navigator";
const SERVER: &str = "soulshale-lobby.server";
const SET_LOBBY: &str = "soulshale-lobby.setlobby";
const RELOAD: &str = "soulshale-lobby.reload";

/// The player that runs a command; the console gets an English message instead.
fn player_of(inv: &Invocation<'_>) -> Result<Option<Uuid>> {
    match inv.player() {
        Ok(player) => Ok(Some(player.uuid())),
        Err(_) => {
            inv.reply(&text(Lang::En, Msg::PlayersOnly, &[]))?;
            Ok(None)
        }
    }
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // Everyone may use the navigation commands; the permission plugin can revoke them.
    load.permission(HUB, PermissionDefault::True)?;
    load.permission(NAVIGATOR, PermissionDefault::True)?;
    load.permission(SERVER, PermissionDefault::True)?;
    load.permission(SET_LOBBY, PermissionDefault::Op)?;
    load.permission(RELOAD, PermissionDefault::Op)?;

    // /hub and /lobby: back to the lobby spawn.
    for name in ["hub", "lobby"] {
        load.command(
            Command::<Lobby>::literal(name)
                .requires(HUB)
                .executes(|lobby, _, inv| {
                    let Some(uuid) = player_of(inv)? else {
                        return Ok(0);
                    };
                    let lang = lang_of(lobby, uuid);
                    let Some(spawn) = lobby.settings.spawn()? else {
                        inv.reply(&text(lang, Msg::SpawnMissing, &[]))?;
                        return Ok(0);
                    };
                    spawn::teleport(uuid, spawn)?;
                    inv.reply(&text(lang, Msg::SentToSpawn, &[]))?;
                    Ok(1)
                }),
        )?;
    }

    // /navigator: the server menu without the compass.
    load.command(
        Command::<Lobby>::literal("navigator")
            .requires(NAVIGATOR)
            .executes(|lobby, _, inv| {
                let Some(uuid) = player_of(inv)? else {
                    return Ok(0);
                };
                navigator::request(lobby, uuid)?;
                Ok(1)
            }),
    )?;

    // /server <name>: connect to a server of the proxy.
    load.command(
        Command::<Lobby>::literal("server").requires(SERVER).then(
            Command::<Lobby>::argument("name", ArgType::Word)
                .suggests(|lobby, _, _| Ok(lock(&lobby.network).servers.clone()))
                .executes(|lobby, _, inv| {
                    let Some(uuid) = player_of(inv)? else {
                        return Ok(0);
                    };
                    let typed = inv.string("name").unwrap_or_default().to_owned();
                    let servers = lock(&lobby.network).servers.clone();
                    // The proxy's spelling, once it has told us its servers.
                    let name = if servers.is_empty() {
                        Some(typed)
                    } else {
                        servers
                            .into_iter()
                            .find(|server| server.eq_ignore_ascii_case(&typed))
                    };
                    let Some(name) = name else {
                        inv.reply(&text(lang_of(lobby, uuid), Msg::NoServer, &[]))?;
                        return Ok(0);
                    };
                    navigator::connect(lobby, uuid, &name)?;
                    Ok(1)
                }),
        ),
    )?;

    // /lobbyreload: read config.toml again, from the console or in game.
    load.command(
        Command::<Lobby>::literal("lobbyreload")
            .requires(RELOAD)
            .executes(|lobby, _, inv| {
                let lang = inv
                    .player()
                    .map_or(Lang::En, |player| lang_of(lobby, player.uuid()));
                // The host logs what is wrong with the file.
                if lobby.settings.reload().is_err() {
                    inv.reply(&text(lang, Msg::ReloadFailed, &[]))?;
                    return Ok(0);
                }
                inv.reply(&text(lang, Msg::Reloaded, &[]))?;
                Ok(1)
            }),
    )?;

    // /setlobby: the place every player lands on join.
    load.command(
        Command::<Lobby>::literal("setlobby")
            .requires(SET_LOBBY)
            .executes(|lobby, _, inv| {
                let Some(uuid) = player_of(inv)? else {
                    return Ok(0);
                };
                let (settings, lang) = (lobby.settings, lang_of(lobby, uuid));
                spawn::on_player(uuid, move |ctx| {
                    let here = ctx.entity(uuid).location()?;
                    let place = sane_place(
                        [here.pos.x, here.pos.y, here.pos.z],
                        f64::from(here.yaw),
                        f64::from(here.pitch),
                    );
                    // A world the config cannot name would send players to the wrong world.
                    let Some(world) = settings.world_name(here.world).filter(|_| place.is_some())
                    else {
                        return Player::new(uuid).send(text(lang, Msg::SpawnNotSaved, &[]));
                    };
                    settings.set_spawn(&here, &world)?;
                    let [x, y, z] = [here.pos.x, here.pos.y, here.pos.z].map(|c| format!("{c:.1}"));
                    Player::new(uuid).send(text(lang, Msg::SpawnSet, &[&x, &y, &z]))
                })?;
                Ok(1)
            }),
    )?;
    Ok(())
}
