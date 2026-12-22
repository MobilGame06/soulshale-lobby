//! What a player gets when it joins the lobby.

use std::sync::Arc;

use soulshale_plugin::abi;
use soulshale_plugin::prelude::*;

use crate::effects;
use crate::lang::{Lang, lang_of};
use crate::proxy;
use crate::spawn;
use crate::state::{Lobby, lock, player_id};

/// Every slot of a player's inventory in the names of `/item`.
fn all_slots() -> impl Iterator<Item = String> {
    (0..9)
        .map(|i| format!("hotbar.{i}"))
        .chain((0..27).map(|i| format!("container.{i}")))
        .chain(
            [
                "armor.head",
                "armor.chest",
                "armor.legs",
                "armor.feet",
                "weapon.offhand",
            ]
            .map(String::from),
        )
}

/// The compass that opens the navigator.
pub fn navigator_item() -> Result<ItemStack> {
    ItemStack::of("minecraft:compass", 1)?.with_name(&text!("<gold>Navigator"))
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    load.on::<event::PlayerJoin>().handle(|lobby, ctx, e| {
        if !lobby.settings.show_join_message() {
            e.set_message(&Text::plain(""));
        }
        lock(&lobby.online).insert(player_id(e.player()));
        // These calls fire events of their own (game mode, flight, food, inventory) that this
        // plugin handles as well. Made inside this handler they would reach it again while it
        // is still running, and the host drops such a call with a warning. So they run as a
        // task on the player's owner, after the handler.
        let uuid = e.player();
        let compass_slot = lobby.settings.compass_slot();
        let own_food = Arc::clone(&lobby.own_food);
        spawn::on_player(uuid, move |ctx| {
            let player = ctx.player(uuid);
            player.set_game_mode(i64::from(abi::game_mode::ADVENTURE))?;
            player.set_may_fly(true)?;
            // The protection cancels food changes; this one is ours.
            let id = player_id(uuid);
            lock(&own_food).insert(id);
            let food = player.set_food(20);
            lock(&own_food).remove(&id);
            food?;
            // Start from an empty inventory so the compass never stacks up.
            let empty = ItemStack::of("minecraft:air", 1)?;
            for slot in all_slots() {
                player.entity().set_slot(&slot, &empty)?;
            }
            let slot = format!("hotbar.{compass_slot}");
            player.entity().set_slot(&slot, &navigator_item()?)
        })?;
        let player = ctx.player(e.player());
        player.player().announce_channels(&[proxy::CHANNEL])?;
        let at = player.entity().location()?.pos;
        let language = if lang_of(lobby, e.player()) == Lang::De {
            "de"
        } else {
            "en"
        };
        if let Some(welcome) = lobby.settings.welcome(language) {
            let welcome = lobby.resolve(e.player(), &welcome);
            player.player().send(Text::mini(&welcome))?;
        }
        if lobby.settings.effects_enabled() {
            effects::welcome(&player.player(), at)?;
        }
        Ok(())
    })?;
    load.on::<event::PlayerLeave>().handle(|lobby, _, e| {
        if !lobby.settings.show_quit_message() {
            e.set_message(&Text::plain(""));
        }
        lobby.forget(e.player());
        Ok(())
    })?;
    Ok(())
}
