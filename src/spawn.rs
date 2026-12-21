//! The lobby spawn: where players land on every join, and where the void sends them back.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::state::Lobby;

/// Runs `f` on the owner of a player. Commands run on the global owner, which owns no
/// player: anything that touches the player's entity has to be scheduled like this.
pub fn on_player(
    player: Uuid,
    f: impl FnOnce(&Ctx<'_>) -> Result<()> + Send + 'static,
) -> Result<()> {
    scheduler::run_on(scheduler::owner_of_entity(player)?, 0, f)?;
    Ok(())
}

/// Teleports a player to a place and stops its fall.
pub fn teleport(player: Uuid, to: abi::Location) -> Result<()> {
    on_player(player, move |ctx| {
        ctx.entity(player).teleport(&to)?;
        ctx.entity(player).set_velocity(abi::Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        })
    })
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // Every join lands at the lobby spawn instead of the place the player logged out.
    load.on::<event::PlayerSpawnLocation>()
        .handle(|lobby, _, e| {
            if let Some(spawn) = lobby.settings.spawn()? {
                e.set_location(spawn);
            }
            Ok(())
        })?;

    // Falling into the void sends the player back. Movement runs on the network side, so the
    // teleport is a task on the player's owner.
    load.on::<event::PlayerMove>().handle(|lobby, _, e| {
        if e.to().pos.y >= lobby.settings.void_y() {
            return Ok(());
        }
        let Some(spawn) = lobby.settings.spawn()? else {
            return Ok(());
        };
        teleport(e.player(), spawn)?;
        Ok(())
    })?;
    Ok(())
}
