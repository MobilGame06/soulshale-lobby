//! Soulshale Lobby: a lobby plugin for a Soulshale server behind Velocity/BungeeCord.
//!
//! A lobby plugin for a Velocity/BungeeCord network:
//!
//! * [`join`]: adventure mode, no join message, the "Navigator" compass.
//! * [`navigator`]: asks the proxy for its servers and shows them in a menu.
//! * [`protection`]: nothing can be broken, placed, damaged, dropped or spawned.
//! * [`double_jump`]: toggling flight in the air launches the player.
//! * [`spawn`]: a settable lobby spawn every player lands on, and a void rescue.
//! * [`commands`], [`world_rules`], [`lang`], [`effects`], [`settings`].

#![forbid(unsafe_code)]

mod commands;
mod double_jump;
mod effects;
mod join;
mod lang;
mod navigator;
mod protection;
mod proxy;
mod settings;
mod spawn;
mod state;
mod world_rules;

use soulshale_plugin::prelude::*;

use crate::settings::Settings;
use crate::state::Lobby;

impl Plugin for Lobby {
    fn load(load: &mut Load<Self>) -> Result<Self> {
        load.channel(proxy::CHANNEL)?;
        let settings = Settings::new(load.config(settings::DEFAULTS)?);
        let lobby = Lobby::new(load.key("minecraft:compass")?, settings);

        lang::register(load)?;
        join::register(load)?;
        navigator::register(load)?;
        protection::register(load)?;
        double_jump::register(load)?;
        spawn::register(load)?;
        world_rules::register(load)?;
        commands::register(load)?;
        Ok(lobby)
    }
}

soulshale_plugin::export_plugin!(Lobby);
