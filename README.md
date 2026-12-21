# Soulshale Lobby

A lobby plugin for a [Soulshale](https://soulshale.org) server that sits behind a
Velocity or BungeeCord proxy. It is a native Soulshale plugin written in Rust.

**Status:** early release (0.1.0), built against Soulshale `0.1.0-beta.35` for Minecraft
`26.4.1`. Soulshale's plugin API is stable at major version 1; the plugin needs API `1.0`.

## Features

- **Server navigator.** Players get a compass in the middle of the hotbar. A right click
  opens a menu of the proxy's servers with live player counts. A click connects. Icons and
  descriptions are configurable per server, and the server you are on is highlighted.
- **Lobby spawn.** Set it with `/setlobby`. Every player lands there on every join, not
  where they logged out. `/hub` and `/lobby` bring players back.
- **Void rescue.** Players that fall below a configurable height return to the spawn.
- **Lobby protection.** No breaking, placing, damage, hunger, item drops, pickups or natural
  mob spawns (creative mode is exempt).
- **World rules.** No fire, explosions, redstone or trampling of farmland. Fixed time of day
  and clear weather.
- **Double jump.** Double tap jump to launch forward and up, with particles and a sound.
- **Languages.** German and English, chosen by the player's client language.

## Requirements

- Soulshale `0.1.0-beta.35` (Minecraft `26.4.1`) with plugins enabled (the default).
- A proxy that answers the BungeeCord plugin message channel. Velocity does by default
  (`bungee-plugin-message-channel = true` in `velocity.toml`). Backend and proxy must forward
  player information, for Velocity `player-info-forwarding-mode = "modern"` and the proxy's
  secret as `proxy.velocity-secret` in `soulshale.toml`.

## Install

1. Download the zip of your platform from the releases and unpack it into the server's
   `plugins/` folder. The result is `plugins/soulshale-lobby/` with `plugin.toml` and the
   library (`soulshale_lobby.dll` on Windows, `libsoulshale_lobby.so` on Linux).
2. Start the server once. `plugins/soulshale-lobby/config.toml` is written with the defaults.
3. Join as an operator, stand where players should arrive and run `/setlobby`.

## Commands and permissions

| Command | Who | What |
|---|---|---|
| `/hub`, `/lobby` | everyone | teleport to the lobby spawn |
| `/navigator` | everyone | open the server menu without the compass |
| `/server <name>` | everyone | connect to a server of the proxy (tab completion) |
| `/setlobby` | permission `soulshale-lobby.setlobby` (operators by default) | set the lobby spawn |

## Configuration

`plugins/soulshale-lobby/config.toml`:

```toml
[spawn]            # written by /setlobby
set = true
world = "world"
x = 0.0
y = 64.0
z = 0.0
yaw = 0.0
pitch = 0.0

[void]
y = -20.0          # below this height players return to the spawn

[world]
time = 6000        # fixed time of day in ticks, -1 leaves the time alone
clear_weather = true

# Optional look of a server in the navigator, by its name in the proxy:
[servers.paper]
icon = "minecraft:grass_block"
description_en = "Classic survival"
description_de = "Klassisches Survival"
```

Servers without an entry get a stable icon picked from their name; the server named
`lobby` is a compass. Changes need a restart (or `soulshale plugin reload soulshale-lobby`
with `plugins.development = true`).

## Known limits

- The navigator shows player counts but not whether a server is offline; the proxy's plugin
  message protocol does not report that.
- The fixed time tries the game rules `advance_time` and `do_daylight_cycle`; which one the
  Minecraft version knows decides whether the clock stops. The time is set on every join.

## Build

Rust `1.99.0` is pinned by `rust-toolchain.toml`.

```sh
cargo build --release     # target/release/soulshale_lobby.dll or libsoulshale_lobby.so
cargo test
cargo clippy --release -- -D warnings
cargo fmt --check
```

Copy `plugin.toml` and the library into `plugins/soulshale-lobby/`.

## Layout

| Module | Job |
|---|---|
| `join.rs` | adventure mode, empty inventory, compass, welcome effect |
| `spawn.rs` | lobby spawn on every join, void rescue |
| `navigator.rs` | server menu with live player counts, connect on click |
| `commands.rs` | `/hub`, `/lobby`, `/navigator`, `/server`, `/setlobby` |
| `protection.rs` | no breaking, placing, damage, hunger, drops, mobs |
| `world_rules.rs` | no fire, explosions, redstone, trampling; time and weather |
| `double_jump.rs` | double jump |
| `effects.rs` | particles and sounds |
| `lang.rs` | German and English messages |
| `proxy.rs` | BungeeCord plugin message codec (unit tested) |
| `settings.rs`, `state.rs` | config access and shared state |

Releases: push a tag like `v0.1.0`; the workflow builds Windows and Linux zips and attaches
them to a GitHub release. See `CHANGELOG.md`.
