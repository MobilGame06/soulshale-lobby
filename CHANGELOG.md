# Changelog

## Unreleased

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
