//! The plugin's shared state.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use soulshale_plugin::prelude::*;

use crate::lang::Languages;
use crate::settings::Settings;

/// A player's UUID in a hashable form (`Uuid` itself is not `Hash`).
pub type PlayerId = (u64, u64);

pub fn player_id(uuid: Uuid) -> PlayerId {
    (uuid.hi, uuid.lo)
}

/// Locks a mutex; a poisoned lock still holds usable data.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Lobby {
    pub settings: Settings,
    /// The item that opens the navigator.
    pub compass: Key,
    /// What the proxy told us about its servers.
    pub network: Mutex<Network>,
    /// Players waiting for the proxy's answer to `GetServers`.
    pub pending: Mutex<HashSet<PlayerId>>,
    /// Per player: the server behind every slot of its open navigator.
    pub menus: Arc<Mutex<HashMap<PlayerId, HashMap<i32, String>>>>,
    /// Players that used their double jump and have not landed yet.
    pub airborne: Mutex<HashSet<PlayerId>>,
    /// Players in creative mode: they keep their normal flight.
    pub creative: Mutex<HashSet<PlayerId>>,
    /// Players that are online.
    pub online: Mutex<HashSet<PlayerId>>,
    /// The client language of every player.
    pub languages: Mutex<Languages>,
}

/// The proxy's servers as last reported.
#[derive(Debug, Default)]
pub struct Network {
    /// The name of this server in the proxy.
    pub current: Option<String>,
    pub servers: Vec<String>,
    pub players: HashMap<String, i32>,
}

impl Lobby {
    pub fn new(compass: Key, settings: Settings) -> Self {
        Self {
            settings,
            compass,
            network: Mutex::default(),
            pending: Mutex::default(),
            menus: Arc::default(),
            airborne: Mutex::default(),
            creative: Mutex::default(),
            online: Mutex::default(),
            languages: Mutex::default(),
        }
    }

    /// Whether an entity is a player that is online.
    pub fn is_player(&self, entity: Uuid) -> bool {
        lock(&self.online).contains(&player_id(entity))
    }

    /// Whether a player is in creative mode.
    pub fn is_creative(&self, player: Uuid) -> bool {
        lock(&self.creative).contains(&player_id(player))
    }

    /// Forgets everything about a player that left.
    pub fn forget(&self, player: Uuid) {
        let id = player_id(player);
        lock(&self.pending).remove(&id);
        lock(&self.menus).remove(&id);
        lock(&self.airborne).remove(&id);
        lock(&self.creative).remove(&id);
        lock(&self.languages).remove(&id);
        lock(&self.online).remove(&id);
    }
}
