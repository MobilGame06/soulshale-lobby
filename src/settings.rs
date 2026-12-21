//! The plugin's `config.toml`.

use soulshale_plugin::Config;
use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

/// The defaults written on the first start.
pub const DEFAULTS: &str = include_str!("../config.toml");

#[derive(Clone, Copy, Debug)]
pub struct Settings(Config);

impl Settings {
    pub fn new(config: Config) -> Self {
        Self(config)
    }

    /// The lobby spawn, or `None` while it is not set.
    pub fn spawn(&self) -> Result<Option<abi::Location>> {
        let c = &self.0;
        if !c.bool_or("spawn.set", false) {
            return Ok(None);
        }
        let world = World::find(&c.string_or("spawn.world", "world"))?;
        Ok(Some(abi::Location {
            world: world.0,
            pos: abi::Vec3 {
                x: c.float("spawn.x")?,
                y: c.float("spawn.y")?,
                z: c.float("spawn.z")?,
            },
            yaw: c.float("spawn.yaw")? as f32,
            pitch: c.float("spawn.pitch")? as f32,
        }))
    }

    /// Makes a place the lobby spawn and saves it.
    pub fn set_spawn(&self, at: &abi::Location) -> Result<()> {
        let c = &self.0;
        c.set("spawn.x", &format!("{:.3}", at.pos.x))?;
        c.set("spawn.y", &format!("{:.3}", at.pos.y))?;
        c.set("spawn.z", &format!("{:.3}", at.pos.z))?;
        c.set("spawn.yaw", &format!("{:.1}", at.yaw))?;
        c.set("spawn.pitch", &format!("{:.1}", at.pitch))?;
        c.set("spawn.set", "true")?;
        c.save()
    }

    /// The height below which players are sent back to the spawn.
    pub fn void_y(&self) -> f64 {
        self.0.float("void.y").unwrap_or(-20.0)
    }

    /// The fixed time of day, if there is one.
    pub fn fixed_time(&self) -> Option<i64> {
        self.0.int("world.time").ok().filter(|time| *time >= 0)
    }

    pub fn clear_weather(&self) -> bool {
        self.0.bool_or("world.clear_weather", true)
    }

    /// The icon a server has in the config, if any.
    pub fn server_icon(&self, server: &str) -> Option<String> {
        Some(self.0.string_or(&format!("servers.{server}.icon"), ""))
            .filter(|icon| !icon.is_empty())
    }

    /// The description of a server in a language (`en` or `de`), if any.
    pub fn server_description(&self, server: &str, language: &str) -> Option<String> {
        let description = self
            .0
            .string_or(&format!("servers.{server}.description_{language}"), "");
        Some(description).filter(|text| !text.is_empty())
    }
}
