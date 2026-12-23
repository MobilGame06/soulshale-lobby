//! Double jump: toggling flight in the air launches the player instead.
//!
//! The player may fly (so the client sends the toggle on a double tap of
//! the jump key), the toggle is cancelled and the player is thrown along its view direction
//! with a fixed upward speed. Landing re-arms the jump.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::effects;
use crate::state::{Lobby, lock, player_id};

/// Blocks per tick upwards at the default strength.
const UP: f64 = 1.0;

/// The launch: the player's view direction along the ground and a fixed upward speed, each
/// scaled by its strength from the config.
fn launch_velocity(yaw: f32, pitch: f32, (horizontal, vertical): (f64, f64)) -> abi::Vec3 {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    abi::Vec3 {
        x: -yaw.sin() * pitch.cos() * horizontal,
        y: UP * vertical,
        z: yaw.cos() * pitch.cos() * horizontal,
    }
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // The toggle arrives from the network, not on the player's owner: cancelling is allowed
    // there, everything that touches the player runs as a task on the player's owner.
    load.on::<event::PlayerToggleFlight>()
        .handle(|lobby, _, e| {
            let uuid = e.player();
            if !e.on() || lock(&lobby.creative).contains(&player_id(uuid)) {
                return Ok(());
            }
            // Always refused: with the double jump off nobody gets to fly either.
            e.cancel();
            let jump = lobby.settings.double_jump_enabled()
                && lock(&lobby.airborne).insert(player_id(uuid));
            let power = lobby.settings.double_jump_power();
            let effects = lobby.settings.effects_enabled();
            let owner = scheduler::owner_of_entity(uuid)?;
            scheduler::run_on(owner, 0, move |ctx| {
                let player = ctx.player(uuid);
                player.set_flying(false)?;
                if jump {
                    let at = player.entity().location()?;
                    player
                        .entity()
                        .set_velocity(launch_velocity(at.yaw, at.pitch, power))?;
                    if effects {
                        effects::jump(&player.player(), at.pos)?;
                    }
                }
                Ok(())
            })?;
            Ok(())
        })?;

    // Creative and spectator players keep their own flight. Nested: the join sets the game mode
    // from a task of this plugin, and the host refuses (with a warning) an event handler that
    // would run inside it unless it allows that. This handler only updates the plugin's own
    // state and calls nothing, so it is safe to nest.
    load.on::<event::PlayerGameModeChange>()
        .nested()
        .handle(|lobby, _, e| {
            let id = player_id(e.player());
            if e.to() == abi::game_mode::CREATIVE || e.to() == abi::game_mode::SPECTATOR {
                lock(&lobby.creative).insert(id);
            } else {
                lock(&lobby.creative).remove(&id);
            }
            Ok(())
        })?;

    // Landing re-arms the jump. The movement packet says whether the client is on the ground.
    load.on::<event::PlayerMove>().handle(|lobby, _, e| {
        if e.flags() & abi::worlds::move_flag::ON_GROUND != 0 {
            lock(&lobby.airborne).remove(&player_id(e.player()));
        }
        Ok(())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_goes_up_and_along_the_view_direction() {
        let v = launch_velocity(0.0, 0.0, (1.0, 1.0)); // looking south (+z)
        assert!((v.z - 1.0).abs() < 1e-9 && v.x.abs() < 1e-9 && v.y == UP);
        let v = launch_velocity(90.0, 0.0, (1.0, 1.0)); // looking west (-x)
        assert!((v.x + 1.0).abs() < 1e-9);
    }

    #[test]
    fn strength_scales_each_part() {
        let v = launch_velocity(0.0, 0.0, (2.0, 0.5));
        assert!((v.z - 2.0).abs() < 1e-9 && (v.y - 0.5).abs() < 1e-9);
    }
}
