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
        // A world that does not exist (any more) is the same as no spawn.
        let Ok(world) = World::find(&c.string_or("spawn.world", "world")) else {
            return Ok(None);
        };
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

    /// Reads `config.toml` again. An invalid file is an error and the old values stay.
    pub fn reload(&self) -> Result<()> {
        soulshale_plugin::raw::data::config_load(DEFAULTS)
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

    /// Whether players respawn (after a death, out of the End, at a bed or anchor) at the lobby
    /// spawn.
    pub fn respawn_at_spawn(&self) -> bool {
        self.0.bool_or("spawn.respawn_at_spawn", true)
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

    /// Whether the double jump is on.
    pub fn double_jump_enabled(&self) -> bool {
        self.0.bool_or("double_jump.enabled", true)
    }

    /// The launch strength along the view direction and upwards, both as a multiplier.
    pub fn double_jump_power(&self) -> (f64, f64) {
        let power = |key: &str| self.0.float(key).unwrap_or(1.0).clamp(0.0, 5.0);
        (
            power("double_jump.horizontal"),
            power("double_jump.vertical"),
        )
    }

    /// Whether particles and sounds play.
    pub fn effects_enabled(&self) -> bool {
        self.0.bool_or("effects.enabled", true)
    }

    /// Whether players in creative mode may build and pick up items.
    pub fn creative_build(&self) -> bool {
        self.0.bool_or("protection.creative_build", true)
    }

    /// Whether the vanilla "joined the game" message shows.
    pub fn show_join_message(&self) -> bool {
        self.0.bool_or("messages.join", false)
    }

    /// Whether the vanilla "left the game" message shows.
    pub fn show_quit_message(&self) -> bool {
        self.0.bool_or("messages.quit", false)
    }

    /// The private welcome message of a language (`en` or `de`), if there is one.
    pub fn welcome(&self, language: &str) -> Option<String> {
        Some(
            self.0
                .string_or(&format!("messages.welcome_{language}"), ""),
        )
        .filter(|text| !text.is_empty())
    }

    /// Whether placeholders (`%player_name%`, `{server_online}`) in the welcome message and the
    /// navigator texts are resolved through the host's placeholder service.
    pub fn placeholders_enabled(&self) -> bool {
        self.0.bool_or("placeholders.enabled", true)
    }

    /// The hotbar slot (0-8) of the navigator compass.
    pub fn compass_slot(&self) -> i64 {
        self.0.int("join.compass_slot").unwrap_or(4).clamp(0, 8)
    }

    /// The servers of a hand-made navigator, in order; `None` lists every server of the proxy.
    pub fn custom_servers(&self) -> Option<Vec<String>> {
        if !self
            .0
            .string_or("navigator.mode", "auto")
            .eq_ignore_ascii_case("custom")
        {
            return None;
        }
        let list = self.0.toml("navigator.servers").unwrap_or_default();
        let mut servers: Vec<String> = Vec::new();
        for name in parse_list(&list) {
            if !servers.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                servers.push(name);
            }
        }
        Some(servers)
    }

    /// The name shown for a server (MiniMessage allowed); the proxy name by default.
    pub fn server_name(&self, server: &str) -> String {
        Some(self.0.string_or(&format!("servers.{server}.name"), ""))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("<yellow>{server}"))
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

/// The strings of a TOML array such as `["lobby", "paper"]`.
fn parse_list(toml: &str) -> Vec<String> {
    toml.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|item| item.trim().trim_matches(['"', '\'']).trim())
        .filter(|item| !item.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respawn_at_spawn_is_on_in_the_defaults() {
        let line = DEFAULTS
            .lines()
            .find(|l| l.trim_start().starts_with("respawn_at_spawn"))
            .expect("the default config has the key");
        assert!(line.replace(' ', "").ends_with("=true"));
    }

    #[test]
    fn parses_a_toml_array() {
        assert_eq!(parse_list(r#"["lobby", "paper"]"#), ["lobby", "paper"]);
        assert_eq!(parse_list("['a','b',]"), ["a", "b"]);
        assert!(parse_list("[]").is_empty());
        assert!(parse_list("").is_empty());
    }
}
