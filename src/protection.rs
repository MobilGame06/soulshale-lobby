//! Lobby protection: players cannot change or hurt anything.
//!
//! None of these handlers reads game state through the context: the events fire on whichever
//! owner the world ticks on, and the plugin tracks who is online and who is in creative mode
//! itself ([`Lobby::is_player`], [`Lobby::is_creative`]).

use soulshale_plugin::prelude::*;

use crate::state::{Lobby, lock, player_id};

/// The first hotbar slot and the off hand in the player inventory menu.
const MENU_HOTBAR: i32 = 36;
const MENU_OFFHAND: i32 = 45;

/// Whether a creative inventory change must be refused: the compass slot and the off hand keep
/// their item, the compass appears nowhere else, and stacks are never thrown away.
fn guards_creative_slot(slot: i32, compass_slot: i64, holds_compass: bool) -> bool {
    slot < 0
        || slot == MENU_OFFHAND
        || i64::from(slot) == i64::from(MENU_HOTBAR) + compass_slot
        || holds_compass
}

/// Whether a food level change must be refused: all of them, except the one the plugin sets
/// itself when a player joins.
fn food_change_refused(set_by_plugin: bool) -> bool {
    !set_by_plugin
}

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

    // Armor stands, item frames, villagers, boats, buckets and beds are left alone as well.
    load.on::<event::PlayerInteractEntity>()
        .handle(|lobby, _, e| {
            if !creative_may_build(lobby, e.player()) {
                e.cancel();
            }
            Ok(())
        })?;
    load.on::<event::PlayerBucket>().handle(|lobby, _, e| {
        if !creative_may_build(lobby, e.player()) {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::PlayerBedEnter>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::VehicleEnter>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::action::HangingBreak>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    load.on::<event::action::HangingPlace>().handle(|_, _, e| {
        e.cancel();
        Ok(())
    })?;
    // The hands and the player's own inventory stay as they are: no moving the compass.
    load.on::<event::PlayerSwapHands>().handle(|lobby, _, e| {
        if !creative_may_build(lobby, e.player()) {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::InventoryClick>().handle(|lobby, _, e| {
        if e.menu_type() == "minecraft:inventory" && !creative_may_build(lobby, e.player()) {
            e.cancel();
        }
        Ok(())
    })?;
    load.on::<event::InventoryDrag>().handle(|lobby, _, e| {
        if e.menu_type() == "minecraft:inventory" && !creative_may_build(lobby, e.player()) {
            e.cancel();
        }
        Ok(())
    })?;

    // Creative players set slots without a click: the compass stays where it is.
    load.on::<event::InventoryCreative>()
        .handle(|lobby, _, e| {
            let item = e.item();
            // This event may run where the item cannot be read: then only the slots protect.
            let holds_compass =
                !item.is_empty() && item.kind().is_ok_and(|kind| kind == lobby.compass);
            if guards_creative_slot(e.slot(), lobby.settings.compass_slot(), holds_compass) {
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
    // Nested: the join sets the food level from a task of this plugin ([`Lobby::own_food`]).
    load.on::<event::PlayerFoodLevelChange>()
        .nested()
        .handle(|lobby, _, e| {
            if food_change_refused(lock(&lobby.own_food).contains(&player_id(e.player()))) {
                e.cancel();
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_plugins_own_food_change_passes() {
        assert!(food_change_refused(false));
        assert!(!food_change_refused(true));
    }

    #[test]
    fn creative_cannot_move_the_compass() {
        // Hotbar slot 4 is menu slot 40; other hotbar and main slots stay free.
        assert!(guards_creative_slot(40, 4, false));
        assert!(!guards_creative_slot(36, 4, false));
        assert!(!guards_creative_slot(20, 4, false));
        assert!(guards_creative_slot(MENU_OFFHAND, 4, false));
        assert!(guards_creative_slot(-1, 4, false));
        assert!(guards_creative_slot(20, 4, true));
    }
}
