//! Particles and sounds.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

/// A burst of particles around a player, visible to it (and so to nobody else; the server
/// sends them to the player only).
pub fn burst(player: &Player, particle: &str, at: abi::Vec3, count: i32) -> Result<()> {
    let spread = abi::Vec3 {
        x: 0.4,
        y: 0.2,
        z: 0.4,
    };
    player.particles(particle, at, spread, 0.05, count)
}

/// The double jump: a puff of cloud under the feet.
pub fn jump(player: &Player, feet: abi::Vec3) -> Result<()> {
    burst(player, "minecraft:cloud", feet, 18)?;
    player.sound("minecraft:entity.bat.takeoff", 0, feet, 1.0, 1.0)
}

/// A joining player: a shower of sparks around it.
pub fn welcome(player: &Player, at: abi::Vec3) -> Result<()> {
    let above = abi::Vec3 {
        x: at.x,
        y: at.y + 1.0,
        z: at.z,
    };
    burst(player, "minecraft:totem_of_undying", above, 40)?;
    player.sound("minecraft:entity.player.levelup", 0, at, 0.6, 1.2)
}
