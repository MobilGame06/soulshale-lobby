//! Lobby protection: players cannot change or hurt anything.
//!
//! None of these handlers reads game state through the context: the events fire on whichever
//! owner the world ticks on, and the plugin tracks who is online and who is in creative mode
//! itself ([`Lobby::is_player`], [`Lobby::is_creative`]).

use soulshale_plugin::prelude::*;

use crate::state::Lobby;

/// Creative players may build and pick up items if the config says so.
fn creative_may_build(lobby: &Lobby, player: Uuid) -> bool {
    lobby.settings.creative_build() && lobby.is_creative(player)
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    // Block and item actions are refused unless the player is in creative mode.
    load.on::<event::BlockBreak>().handle(|lobby, _, e| {
        if !creative_may_build(lobby, e.player()) {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::BlockPlace>().handle(|lobby, _, e| {
        if !creative_may_build(lobby, e.player()) {
            e.cancel();
        }
        Ok(())
    })?;
    // Items are never dropped, not even in creative mode.
    load.on::<event::PlayerDropItem>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::EntityPickupItem>().handle(|lobby, _, e| {
        if lobby.is_player(e.entity()) && !creative_may_build(lobby, e.entity()) {
            e.cancel();
        }
        Ok(())
    })?;

    // Nobody hits anybody: the attack itself is refused, so there is no knockback either.
    load.on::<event::PlayerAttackEntity>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;

    // Players take no damage; hunger never moves, so food stays full.
    load.on::<event::EntityDamage>().handle(|lobby, _, e| {
        if lobby.is_player(e.entity()) {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::PlayerFoodLevelChange>()
        .handle(|_, _, e| {
            e.cancel();
            Ok(())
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
