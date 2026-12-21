//! Commands: `/hub`, `/lobby`, `/navigator`, `/server <name>` and `/setlobby`.

use soulshale_plugin::prelude::*;

use crate::lang::{Msg, lang_of, text};
use crate::navigator;
use crate::spawn;
use crate::state::{Lobby, lock};

const SET_LOBBY: &str = "soulshale-lobby.setlobby";

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    load.permission(SET_LOBBY, PermissionDefault::Op)?;

    // /hub and /lobby: back to the lobby spawn.
    for name in ["hub", "lobby"] {
        load.command(Command::<Lobby>::literal(name).executes(|lobby, _, inv| {
            let uuid = inv.player()?.uuid();
            let lang = lang_of(lobby, uuid);
            let Some(spawn) = lobby.settings.spawn()? else {
                inv.reply(&text(lang, Msg::SpawnMissing, &[]))?;
                return Ok(0);
            };
            spawn::teleport(uuid, spawn)?;
            inv.reply(&text(lang, Msg::SentToSpawn, &[]))?;
            Ok(1)
        }))?;
    }

    // /navigator: the server menu without the compass.
    load.command(
        Command::<Lobby>::literal("navigator").executes(|lobby, _, inv| {
            navigator::request(lobby, inv.player()?.uuid())?;
            Ok(1)
        }),
    )?;

    // /server <name>: connect to a server of the proxy.
    load.command(
        Command::<Lobby>::literal("server").then(
            Command::<Lobby>::argument("name", ArgType::Word)
                .suggests(|lobby, _, _| Ok(lock(&lobby.network).servers.clone()))
                .executes(|lobby, _, inv| {
                    let uuid = inv.player()?.uuid();
                    let name = inv.string("name").unwrap_or_default().to_owned();
                    let known = lock(&lobby.network)
                        .servers
                        .iter()
                        .any(|s| s.eq_ignore_ascii_case(&name));
                    if !known && !lock(&lobby.network).servers.is_empty() {
                        inv.reply(&text(lang_of(lobby, uuid), Msg::NoServer, &[]))?;
                        return Ok(0);
                    }
                    navigator::connect(lobby, uuid, &name)?;
                    Ok(1)
                }),
        ),
    )?;

    // /setlobby: the place every player lands on join.
    load.command(
        Command::<Lobby>::literal("setlobby")
            .requires(SET_LOBBY)
            .executes(|lobby, _, inv| {
                let uuid = inv.player()?.uuid();
                let (settings, lang) = (lobby.settings, lang_of(lobby, uuid));
                spawn::on_player(uuid, move |ctx| {
                    let here = ctx.entity(uuid).location()?;
                    settings.set_spawn(&here)?;
                    let [x, y, z] = [here.pos.x, here.pos.y, here.pos.z].map(|c| format!("{c:.1}"));
                    Player::new(uuid).send(text(lang, Msg::SpawnSet, &[&x, &y, &z]))
                })?;
                Ok(1)
            }),
    )?;
    Ok(())
}
