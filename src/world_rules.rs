//! The lobby's world: no fire, no redstone, no explosions, no trampling, a fixed day and clear weather.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::state::Lobby;

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    load.on::<event::BlockBurn>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::BlockIgnite>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::BlockSpread>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::BlockFade>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::EntityExplode>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    // Mobs and falling blocks changing blocks, e.g. trampling farmland.
    load.on::<event::EntityChangeBlock>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    // Redstone stays unpowered: wire, torches, lamps, levers and plates all read 0.
    load.on::<event::BlockRedstone>().handle(|_, _, e| {
        e.set_new_power(0);
        Ok(())
    })?;
    // Players stepping on farmland, pressure plates and tripwires.
    load.on::<event::PlayerInteract>().handle(|_, _, e| {
        if e.action() == abi::events::interact::PHYSICAL {
            e.cancel();
        }
        Ok(())
    })?;

    // The time and weather of the world a player joins.
    load.on::<event::PlayerJoin>().handle(|lobby, _, e| {
        let world = World(e.world());
        if let Some(time) = lobby.settings.fixed_time() {
            world.set_time(time)?;
            for rule in ["advance_time", "do_daylight_cycle"] {
                if world.set_game_rule(rule, "false").is_ok() {
                    break;
                }
            }
        }
        if lobby.settings.clear_weather() {
            world.set_weather(abi::worlds::weather::CLEAR, 1_000_000)?;
        }
        Ok(())
    })?;
    Ok(())
}
