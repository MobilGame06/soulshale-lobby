# Soulshale Lobby

Native Soulshale plugin (Rust) for the lobby of a Velocity/BungeeCord network.

| Module | Job |
|---|---|
| `join.rs` | adventure mode, empty inventory, Navigator compass, welcome effect |
| `spawn.rs` | settable lobby spawn on every join, void rescue |
| `navigator.rs` | server menu with live player counts, `Connect` on click |
| `commands.rs` | `/hub`, `/lobby`, `/navigator`, `/server`, `/setlobby` |
| `protection.rs` | no break/place/damage/hunger/drops/mobs |
| `world_rules.rs` | no fire/explosions/redstone/trampling, fixed time, clear weather |
| `double_jump.rs` | flight toggle in the air launches the player |
| `effects.rs` | particles and sounds |
| `lang.rs` | German/English by client locale |
| `proxy.rs` | BungeeCord plugin message codec (unit tested) |
| `settings.rs`, `state.rs` | config and shared state |

Set the spawn with `/setlobby` (permission `soulshale-lobby.setlobby`, operators by default).

Build (Rust 1.99, pinned by `rust-toolchain.toml`): `cargo build --release`, then copy
`plugin.toml` and `target/release/soulshale_lobby.dll` to `plugins/soulshale-lobby/`.
Check: `cargo test`, `cargo clippy`.
