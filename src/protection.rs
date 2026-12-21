//! Lobby protection: players cannot change or hurt anything.

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::state::Lobby;

fn is_creative(ctx: &Ctx<'_>, player: Uuid) -> Result<bool> {
    Ok(ctx.player(player).game_mode()? == i64::from(abi::game_mode::CREATIVE))
}

fn is_player(ctx: &Ctx<'_>, entity: Uuid) -> Result<bool> {
    Ok(ctx.entity(entity).kind()? == Key::of("minecraft:player")?)
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // Block and item actions are refused unless the player is in creative mode.
    load.on::<event::BlockBreak>().handle(|_, ctx, e| {
        if !is_creative(ctx, e.player())? {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::BlockPlace>().handle(|_, ctx, e| {
        if !is_creative(ctx, e.player())? {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::PlayerDropItem>().handle(|_, ctx, e| {
        if !is_creative(ctx, e.player())? {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::EntityPickupItem>().handle(|_, ctx, e| {
        if is_player(ctx, e.entity())? && !is_creative(ctx, e.entity())? {
            e.cancel();
        }
        Ok(())
    })?;

    // Players take no damage and never get hungry.
    load.on::<event::EntityDamage>().handle(|_, ctx, e| {
        if is_player(ctx, e.entity())? {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::PlayerFoodLevelChange>()
        .handle(|_, ctx, e| {
            e.cancel();
            ctx.player(e.player()).set_food(20)
        })?;

    // No natural mobs and no rain.
    load.on::<event::PreCreatureSpawn>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::WeatherChange>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    Ok(())
}
