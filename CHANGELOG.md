# Changelog

## [1.1.2] - unreleased

Needs Soulshale 0.1.0-beta.37 or newer (Minecraft 26.4.1).

### Added

- Respawn at the lobby spawn: players that die, leave the End or would respawn at a bed or
  respawn anchor respawn at the lobby spawn (world, coordinates, yaw and pitch as set by
  `/setlobby`). New switch `spawn.respawn_at_spawn` (default `true`); with `false`, or while
  no spawn is set, the server decides as before.

### Changed

- Built against Soulshale 0.1.0-beta.37 (was beta.35); the release notes name beta.37.
- The void rescue no longer zeroes the velocity itself: the host stops an entity a plugin
  teleports.
- The navigator opens nothing for a player that left before the proxy answered, and a
  navigator that is closed because its player left is handled without error (the menu close
  event arrives before the leave event).

### Fixed

- `/setlobby` now saves the world too (it only saved the coordinates, so a spawn set outside
  the world named in `spawn.world` sent players to the wrong world). For a world the plugin
  cannot name (not `spawn.world`, `world`, `world_nether` or `world_the_end`) nothing is saved
  and the operator is told to set `spawn.world` by hand.
- A spawn with NaN, infinite or far-out-of-world coordinates (or a NaN yaw or pitch) is treated
  as no spawn instead of teleporting players there; yaw is wrapped and pitch clamped.
- A `void.y` of NaN no longer sends every move to the spawn, and a spawn below `void.y` no
  longer teleports the player on every step.
- The navigator's no-answer timeout of an earlier request (or of a player that left and came
  back) no longer cancels a newer request; player counts from the proxy channel are bounded in
  number and name length; a server name typed in `/server` cannot inject MiniMessage tags.

- The warning `Plugin soulshale-lobby was called again while in a call (an event handler)` at
  the first login: the game mode and food level the join sets fire events the plugin handles
  itself, and the host refuses such a nested handler unless it is marked as nested. Both
  handlers only update the plugin's own state and are now nested, so they run and the warning
  is gone. This also keeps the creative tracking correct.

## 1.1.1

- Fixed the warning `Plugin soulshale-lobby was called again while in a call (an event handler)` on join. The join handler set the game mode, flight, food and inventory directly, and each of these fires an event the plugin handles itself, which the host drops while the handler runs. They now run as a task on the player's owner right after the join handler, so the plugin's own handlers see these events normally. The food change the plugin sets itself is let through the hunger protection.

## 1.1.0

- Optional placeholder support: `%name%` and `{name}` in the welcome message and in the navigator's server names and descriptions are resolved through the host's placeholder service, so any installed provider (for example soulshale-placeholders) works. No dependency: without a provider the text stays as written. `[placeholders] enabled` switches it off.

## 1.0.0

Release: one `.soul` package for Linux, Windows and macOS (x86_64 and aarch64) with checksums.

First release, for Soulshale 0.1.0-beta.35 (Minecraft 26.4.1).

- Server navigator: a compass opens a menu of the proxy's servers with live player counts,
  configurable icons, names and descriptions; a click connects. The menu is 3 to 6 rows,
  sized by the number of servers. `mode = "auto"` lists the proxy's servers, `mode = "custom"`
  lists the servers you name in `navigator.servers`.
- Settable lobby spawn: every player lands there on every join; `/setlobby`, `/hub`, `/lobby`.
- Void rescue back to the spawn.
- Lobby protection: no breaking, placing, damage, hitting, hunger, drops (also in creative), pickups, mob spawns.
- World rules: no fire, explosions, redstone, trampling; fixed time and clear weather.
- Double jump with particles and sound; strength configurable or off.
- Configurable compass slot, creative building and effects.
- Join and quit messages can be switched on; optional welcome message per language.
- `/lobbyreload` reads the config again.
- A permission node for every command; edge cases: no proxy answer, empty list, missing spawn
  world, spam cooldowns, block and entity interaction, quiet quit message.
- Commands `/navigator`, `/server <name>` with tab completion.
- German and English messages by client locale.
