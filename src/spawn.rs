//! The lobby spawn: where players land on every join, and where the void sends them back.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::settings::needs_rescue;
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

/// Teleports a player to a place. The host stops an entity a plugin teleports (velocity zero,
/// so the fall ends), so nothing else is needed to stop a fall from the void.
pub fn teleport(player: Uuid, to: abi::Location) -> Result<()> {
    on_player(player, move |ctx| ctx.entity(player).teleport(&to))
}

/// Where a respawning player goes: the lobby spawn if respawning there is on and a spawn is
/// set; otherwise `None`, which leaves the host's choice (bed, anchor, world spawn) alone.
pub fn respawn_target(enabled: bool, spawn: Option<abi::Location>) -> Option<abi::Location> {
    if enabled { spawn } else { None }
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

    // Players that die, leave the End or come back from a bed or anchor respawn at the lobby
    // spawn too, in whatever world it is in. The event runs where the player died: nothing
    // here touches the player, it only changes the place.
    load.on::<event::PlayerRespawnLocation>()
        .handle(|lobby, _, e| {
            let spawn = lobby.settings.spawn()?;
            if let Some(at) = respawn_target(lobby.settings.respawn_at_spawn(), spawn) {
                e.set_location(at);
            }
            Ok(())
        })?;

    // Falling into the void sends the player back. Movement runs on the network side, so the
    // teleport is a task on the player's owner.
    load.on::<event::PlayerMove>().handle(|lobby, _, e| {
        let void_y = lobby.settings.void_y();
        if e.to().pos.y >= void_y {
            return Ok(());
        }
        let Some(spawn) = lobby.settings.spawn()? else {
            return Ok(());
        };
        if needs_rescue(e.to().pos.y, void_y, spawn.pos.y) {
            teleport(e.player(), spawn)?;
        }
        Ok(())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(y: f64) -> abi::Location {
        abi::Location {
            world: abi::WorldHandle {
                index: 1,
                generation: 0,
            },
            pos: abi::Vec3 { x: 1.0, y, z: 3.0 },
            yaw: 90.0,
            pitch: 5.0,
        }
    }

    #[test]
    fn respawn_uses_the_spawn_when_on() {
        let at = respawn_target(true, Some(place(64.0))).expect("a target");
        assert_eq!(at.pos.y, 64.0);
        assert_eq!(at.yaw, 90.0);
        assert_eq!(at.pitch, 5.0);
    }

    #[test]
    fn respawn_is_left_alone_when_off_or_no_spawn() {
        assert!(respawn_target(false, Some(place(64.0))).is_none());
        assert!(respawn_target(true, None).is_none());
        assert!(respawn_target(false, None).is_none());
    }
}
