//! Double jump: toggling flight in the air launches the player instead.
//!
//! The player may fly (so the client sends the toggle on a double tap of
//! the jump key), the toggle is cancelled and the player is thrown along its view direction
//! with a fixed upward speed. Landing re-arms the jump.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::effects;
use crate::state::{Lobby, lock, player_id};

/// Blocks per tick upwards, (the view direction with Y fixed to 1).
const UP: f64 = 1.0;

/// The horizontal part of the launch: the player's view direction.
fn launch_velocity(yaw: f32, pitch: f32) -> abi::Vec3 {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    abi::Vec3 {
        x: -yaw.sin() * pitch.cos(),
        y: UP,
        z: yaw.cos() * pitch.cos(),
    }
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // The toggle arrives from the network, not on the player's owner: cancelling is allowed
    // there, everything that touches the player runs as a task on the player's owner.
    // The toggle arrives from the network, not on the player's owner: cancelling is allowed
    // there, everything that touches the player runs as a task on the player's owner.
    load.on::<event::PlayerToggleFlight>()
        .handle(|lobby, _, e| {
            let uuid = e.player();
            if !e.on() || lock(&lobby.creative).contains(&player_id(uuid)) {
                return Ok(());
            }
            e.cancel();
            let jump = lock(&lobby.airborne).insert(player_id(uuid));
            let owner = scheduler::owner_of_entity(uuid)?;
            scheduler::run_on(owner, 0, move |ctx| {
                let player = ctx.player(uuid);
                player.set_flying(false)?;
                if jump {
                    let at = player.entity().location()?;
                    player
                        .entity()
                        .set_velocity(launch_velocity(at.yaw, at.pitch))?;
                    effects::jump(&player.player(), at.pos)?;
                }
                Ok(())
            })?;
            Ok(())
        })?;

    // Creative players are left alone.
    load.on::<event::PlayerGameModeChange>()
        .handle(|lobby, _, e| {
            let id = player_id(e.player());
            if e.to() == abi::game_mode::CREATIVE {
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
        let v = launch_velocity(0.0, 0.0); // looking south (+z)
        assert!((v.z - 1.0).abs() < 1e-9 && v.x.abs() < 1e-9 && v.y == UP);
        let v = launch_velocity(90.0, 0.0); // looking west (-x)
        assert!((v.x + 1.0).abs() < 1e-9);
    }
}
