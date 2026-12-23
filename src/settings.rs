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
        let place = sane_place(
            [
                c.float("spawn.x")?,
                c.float("spawn.y")?,
                c.float("spawn.z")?,
            ],
            c.float("spawn.yaw")?,
            c.float("spawn.pitch")?,
        );
        // A spawn that no player could stand on (NaN, far outside the world) is no spawn.
        let Some(([x, y, z], yaw, pitch)) = place else {
            return Ok(None);
        };
        Ok(Some(abi::Location {
            world: world.0,
            pos: abi::Vec3 { x, y, z },
            yaw,
            pitch,
        }))
    }

    /// Reads `config.toml` again. An invalid file is an error and the old values stay.
    pub fn reload(&self) -> Result<()> {
        soulshale_plugin::raw::data::config_load(DEFAULTS)
    }

    /// The name the config knows a world by: the configured one, or a default dimension. `None`
    /// for any other world, whose folder name the plugin cannot read.
    pub fn world_name(&self, world: abi::WorldHandle) -> Option<String> {
        let configured = self.0.string_or("spawn.world", "world");
        [
            configured.as_str(),
            "world",
            "world_nether",
            "world_the_end",
        ]
        .into_iter()
        .find(|name| World::find(name).is_ok_and(|found| found == World(world)))
        .map(str::to_owned)
    }

    /// Makes a place the lobby spawn and saves it; `world` is the name it is known by.
    pub fn set_spawn(&self, at: &abi::Location, world: &str) -> Result<()> {
        let c = &self.0;
        c.set(
            "spawn.world",
            &format!("\"{}\"", world.replace('\\', "\\\\").replace('"', "\\\"")),
        )?;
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
        self.0
            .float("void.y")
            .ok()
            .filter(|y| y.is_finite())
            .unwrap_or(-20.0)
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

/// The farthest a player can be from the origin (the world border's limit), and the height
/// range of a spawn.
const MAX_HORIZONTAL: f64 = 29_999_984.0;
const MIN_Y: f64 = -2048.0;
const MAX_Y: f64 = 4096.0;

/// A place a player can be sent to: finite coordinates inside the world's limits, the yaw
/// wrapped to -180..180 and the pitch kept within -90..90. `None` for anything else.
pub fn sane_place(pos: [f64; 3], yaw: f64, pitch: f64) -> Option<([f64; 3], f32, f32)> {
    let [x, y, z] = pos;
    let ok = x.abs() <= MAX_HORIZONTAL
        && z.abs() <= MAX_HORIZONTAL
        && (MIN_Y..=MAX_Y).contains(&y)
        && yaw.is_finite()
        && pitch.is_finite();
    ok.then(|| {
        let yaw = (yaw + 180.0).rem_euclid(360.0) - 180.0;
        (pos, yaw as f32, pitch.clamp(-90.0, 90.0) as f32)
    })
}

/// Whether a player at height `y` is sent back to the spawn. Not when the spawn is itself below
/// the line: the player would be sent back on every step.
pub fn needs_rescue(y: f64, void_y: f64, spawn_y: f64) -> bool {
    y < void_y && spawn_y >= void_y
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
    fn places_must_be_finite_and_inside_the_world() {
        assert!(sane_place([0.0, 64.0, 0.0], 0.0, 0.0).is_some());
        assert!(sane_place([f64::NAN, 64.0, 0.0], 0.0, 0.0).is_none());
        assert!(sane_place([0.0, f64::INFINITY, 0.0], 0.0, 0.0).is_none());
        assert!(sane_place([3.0e7, 64.0, 0.0], 0.0, 0.0).is_none());
        assert!(sane_place([0.0, 1.0e9, 0.0], 0.0, 0.0).is_none());
        assert!(sane_place([0.0, 64.0, 0.0], f64::NAN, 0.0).is_none());
        assert!(sane_place([0.0, 64.0, 0.0], 0.0, f64::NAN).is_none());
    }

    #[test]
    fn yaw_wraps_and_pitch_clamps() {
        let (_, yaw, pitch) = sane_place([0.0; 3], 450.0, 200.0).unwrap();
        assert!((yaw - 90.0).abs() < 1e-4 && pitch == 90.0);
        let (_, yaw, pitch) = sane_place([0.0; 3], -540.0, -91.0).unwrap();
        assert!((yaw + 180.0).abs() < 1e-4 && pitch == -90.0);
    }

    #[test]
    fn rescue_needs_a_spawn_above_the_line() {
        assert!(needs_rescue(-30.0, -20.0, 64.0));
        assert!(!needs_rescue(-20.0, -20.0, 64.0));
        assert!(!needs_rescue(f64::NAN, -20.0, 64.0));
        assert!(!needs_rescue(-30.0, -20.0, -25.0));
    }

    #[test]
    fn parses_a_toml_array() {
        assert_eq!(parse_list(r#"["lobby", "paper"]"#), ["lobby", "paper"]);
        assert_eq!(parse_list("['a','b',]"), ["a", "b"]);
        assert!(parse_list("[]").is_empty());
        assert!(parse_list("").is_empty());
    }
}
