//! The plugin's shared state.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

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
    pub pending: Arc<Mutex<HashSet<PlayerId>>>,
    /// Per player: the server behind every slot of its open navigator.
    pub menus: Arc<Mutex<HashMap<PlayerId, HashMap<i32, String>>>>,
    /// Players that used their double jump and have not landed yet.
    pub airborne: Mutex<HashSet<PlayerId>>,
    /// When a player last used a throttled action.
    pub cooldowns: Mutex<HashMap<(PlayerId, &'static str), Instant>>,
    /// Players in creative or spectator mode: they keep their normal flight.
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
            pending: Arc::default(),
            menus: Arc::default(),
            cooldowns: Mutex::default(),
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

    /// Whether a player is in creative or spectator mode.
    pub fn is_creative(&self, player: Uuid) -> bool {
        lock(&self.creative).contains(&player_id(player))
    }

    /// Whether a player may use an action again; if so, the action counts as used now.
    pub fn throttle(&self, player: Uuid, action: &'static str, window: Duration) -> bool {
        let now = Instant::now();
        let mut cooldowns = lock(&self.cooldowns);
        let key = (player_id(player), action);
        let last = cooldowns.get(&key).copied();
        if !ready(last, now, window) {
            return false;
        }
        cooldowns.insert(key, now);
        true
    }

    /// Forgets everything about a player that left.
    pub fn forget(&self, player: Uuid) {
        let id = player_id(player);
        lock(&self.pending).remove(&id);
        lock(&self.menus).remove(&id);
        lock(&self.cooldowns).retain(|(player, _), _| *player != id);
        lock(&self.airborne).remove(&id);
        lock(&self.creative).remove(&id);
        lock(&self.languages).remove(&id);
        lock(&self.online).remove(&id);
    }
}

/// Whether `window` has passed since `last`.
fn ready(last: Option<Instant>, now: Instant, window: Duration) -> bool {
    last.is_none_or(|last| now.duration_since(last) >= window)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn throttle_window() {
        let start = Instant::now();
        let window = Duration::from_millis(500);
        assert!(ready(None, start, window));
        assert!(!ready(
            Some(start),
            start + Duration::from_millis(100),
            window
        ));
        assert!(ready(Some(start), start + window, window));
    }
}
