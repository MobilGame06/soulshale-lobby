# Soulshale Lobby

A lobby plugin for a [Soulshale](https://soulshale.org) server that sits behind a
Velocity or BungeeCord proxy. It is a native Soulshale plugin written in Rust.

**Version 1.1.2**, built against Soulshale `0.1.0-beta.38` for Minecraft
`26.4.1`; it needs beta.38 or newer. Soulshale's plugin API is stable at major version 1; the plugin needs API `1.0`.

## Features

- **Server navigator.** Players get a compass in the middle of the hotbar. A right click
  opens a menu of the proxy's servers with live player counts. A click connects. The menu
  size adapts to the number of servers (3 to 6 rows). Two modes: `auto` lists every proxy
  server, `custom` lists only the servers you name, in your order. Names, icons and
  descriptions are configurable per server, and the server you are on is highlighted.
- **Lobby spawn.** Set it with `/setlobby`. Every player lands there on every join, not
  where they logged out. `/hub` and `/lobby` bring players back.
- **Respawn at the spawn.** Players that die, leave the End or would respawn at a bed or
  respawn anchor come back at the lobby spawn (`spawn.respawn_at_spawn`, on by default).
- **Void rescue.** Players that fall below a configurable height return to the spawn.
- **Lobby protection.** No breaking, placing, damage, hunger, pickups or natural mob spawns
  (creative mode is exempt from breaking, placing and pickups). Players cannot drop items or
  hit each other, not even in creative mode.
- **World rules.** No fire, explosions, redstone or trampling of farmland. Fixed time of day
  and clear weather.
- **Double jump.** Double tap jump to launch forward and up, with particles and a sound.
- **Languages.** German and English, chosen by the player's client language.

## Plugin directory

This is a native Soulshale plugin (`plugin.toml`, `.soul` package) for the
[Soulshale plugin directory](https://soulshale.org/plugins). The directory lists public
GitHub repositories that carry the topic `soulshale-plugin`; moderators approve the listing. The listing name, icon and category come from `soulshale-plugin.toml` and `assets/icon.png`.

## Requirements

- Soulshale `0.1.0-beta.38` or newer (Minecraft `26.4.1`) with plugins enabled (the default).
- A proxy that answers the BungeeCord plugin message channel. Velocity does by default
  (`bungee-plugin-message-channel = true` in `velocity.toml`). Backend and proxy must forward
  player information, for Velocity `player-info-forwarding-mode = "modern"` and the proxy's
  secret as `proxy.velocity-secret` in `soulshale.toml`.

## Install

1. Download `soulshale-lobby-<version>.soul` from the [releases](../../releases) and put it
   as it is into the server's `plugins/` folder. One package holds the plugin for Linux
   (x86_64, aarch64), Windows (x86_64) and macOS (aarch64, x86_64). Check it against
   `SHA256SUMS`.
2. Start the server once. `plugins/soulshale-lobby/config.toml` is written with the defaults.
3. Join as an operator, stand where players should arrive and run `/setlobby`.

## Commands and permissions

| Command | Permission (default) | What |
|---|---|---|
| `/hub`, `/lobby` | `soulshale-lobby.hub` (everyone) | teleport to the lobby spawn |
| `/navigator` | `soulshale-lobby.navigator` (everyone) | open the server menu without the compass |
| `/server <name>` | `soulshale-lobby.server` (everyone) | connect to a server of the proxy (tab completion, any spelling) |
| `/setlobby` | `soulshale-lobby.setlobby` (operators) | set the lobby spawn to where you stand |
| `/lobbyreload` | `soulshale-lobby.reload` (operators) | read `config.toml` again without a restart; an invalid file keeps the old values |

Every command checks its permission, so a permission plugin can revoke or grant any of them.
`/server` with the name of the server you are on says so instead of reconnecting. All commands
except `/lobbyreload` need a player; the console gets a message.

## Edge cases

The plugin is written for these situations:

- **No proxy or no answer.** If the proxy does not answer the server list within three
  seconds (a standalone server, or `bungee-plugin-message-channel = false`), the player is told
  instead of the menu staying shut. An empty list opens no menu and says so.
- **Spam.** Opening the menu is limited to twice a second and connecting to once every two
  seconds per player.
- **No spawn or a deleted world.** Without `/setlobby`, or when the world of the spawn no
  longer exists, players spawn normally and the void rescue does nothing; `/hub` says that no
  spawn is set. The respawn handler does nothing then either, and with
  `respawn_at_spawn = false` the server decides where players respawn.
- **Custom list.** Duplicate names (any case) are listed once, servers that the proxy does not
  know simply fail to connect with the proxy's own message, and more than 28 servers are cut
  off.
- **Flying.** With the double jump disabled nobody can fly either; creative and spectator
  players keep their own flight.
- **Compass.** It opens the menu on a right click only (not on a left click), also when you
  click a block, and the click does not open chests, doors or buttons. It cannot be moved,
  swapped to the off hand or dropped, also not in creative mode: creative players cannot touch
  its slot or the off hand and cannot copy the compass to another slot.
- **Interaction.** Without creative building nobody can use blocks, armor stands, item frames,
  boats, minecarts, buckets or beds. Nobody drops items or hits others, even in creative mode.
- **Messages.** Join and quit messages are hidden by default (`[messages] join` and `quit`).
  An optional private welcome message per language can be set.
- **Players that leave.** Menus, cooldowns and languages of a player are forgotten at once.

## Navigator

The navigator lists the proxy's servers in a chest menu. Its mode is set in the
`[navigator]` section of the config:

- `mode = "auto"`: every server of the proxy, in the proxy's order. This is the default.
- `mode = "custom"`: only the servers in `servers`, in that order. The names must match the
  server names of the proxy. Up to 28 servers.

Auto mode, the default:

```toml
[navigator]
mode = "auto"
```

Custom mode, with the servers in the order they should appear:

```toml
[navigator]
mode = "custom"
servers = ["survival", "skyblock", "minigames", "creative"]

[servers.survival]
name = "<green><bold>Survival"
icon = "minecraft:grass_block"
description_en = "Classic survival"
description_de = "Klassisches Survival"

[servers.skyblock]
name = "<aqua>Skyblock"
icon = "minecraft:oak_sapling"
```

Each server can have an optional `[servers.<name>]` section with these keys:

- `name`: the shown name, MiniMessage allowed (e.g. `"<green><bold>Survival"`).
- `icon`: an item id (e.g. `minecraft:grass_block`).
- `description_en`, `description_de`: the description shown in the English or German menu.

The size of the menu follows the number of servers: rows = 2 + ceil(servers / 7), at least
3 and at most 6 rows. The servers sit in the inner rows, at most 7 per row, each row
centered. The first and last row and the outer columns are glass panes as a border.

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
respawn_at_spawn = true  # respawn (death, End exit, bed, anchor) at the lobby spawn

[void]
y = -20.0          # below this height players return to the spawn

[world]
time = 6000        # fixed time of day in ticks, -1 leaves the time alone
clear_weather = true

[join]
compass_slot = 4   # hotbar slot 0-8 of the navigator compass

[double_jump]
enabled = true
horizontal = 1.0   # strength multipliers
vertical = 1.0

[protection]
creative_build = true   # creative players may build and pick up; nobody can drop or hit

[messages]
join = false       # vanilla "joined the game" message
quit = false       # vanilla "left the game" message
welcome_en = ""    # private welcome message (MiniMessage) per language, empty for none
welcome_de = ""

[placeholders]
enabled = true     # resolve %player_name%, {perms_prefix}, ... in the welcome message and navigator texts

[effects]
enabled = true     # particles and sounds

[navigator]        # which servers the navigator lists
mode = "auto"      # "auto": all proxy servers; "custom": only `servers`, in this order
servers = ["lobby", "paper"]

# Optional look of a server in the navigator, by its name in the proxy:
[servers.paper]
name = "<green>Paper survival"
icon = "minecraft:grass_block"
description_en = "Classic survival"
description_de = "Klassisches Survival"
```

Servers without an entry get a stable icon picked from their name; the server named
`lobby` is a compass. Apply changes with `/lobbyreload`. The spawn is saved by `/setlobby` itself; edit the
file only while the server is stopped or reload afterwards.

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
| `spawn.rs` | lobby spawn on every join and respawn, void rescue |
| `navigator.rs` | server menu with live player counts, connect on click |
| `commands.rs` | `/hub`, `/lobby`, `/navigator`, `/server`, `/setlobby` |
| `protection.rs` | no breaking, placing, damage, hunger, drops, mobs |
| `world_rules.rs` | no fire, explosions, redstone, trampling; time and weather |
| `double_jump.rs` | double jump |
| `effects.rs` | particles and sounds |
| `lang.rs` | German and English messages |
| `proxy.rs` | BungeeCord plugin message codec (unit tested) |
| `settings.rs`, `state.rs` | config access and shared state |

Releases: update `version` in `plugin.toml` and `CHANGELOG.md`, then push a tag `v<version>`.
The release workflow (the only workflow of the repository) checks that the tag matches the
version, runs `cargo fmt --check`, clippy and the tests, builds the library for the five
platforms (Linux through `cargo zigbuild` against glibc 2.28, like the server), packs them
into `soulshale-lobby-<version>.soul` (`plugin.toml` plus `native/<target>/`) and publishes it
with `SHA256SUMS`. Starting the workflow by hand is a dry run that only uploads the package as
an artifact.

## License

Apache-2.0, see `LICENSE`.
