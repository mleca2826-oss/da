//! Who is frozen, locked, muted and so on. Kept in memory, so it survives a
//! rejoin but not a server restart.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use pumpkin_plugin_api::uuid::Uuid;

#[derive(Default)]
pub struct State {
    pub frozen: HashSet<Uuid>,
    pub inv_locked: HashSet<Uuid>,
    pub muted: HashSet<Uuid>,
    pub vanished: HashSet<Uuid>,
    pub god: HashSet<Uuid>,
    pub flying: HashSet<Uuid>,
    /// Staff who currently have an invsee/endersee window open.
    pub viewers: HashSet<Uuid>,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Never hold this guard across an `.await`.
pub fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Adds or removes `id`. Returns true if it is now in the set.
pub fn toggle(set: &mut HashSet<Uuid>, id: Uuid) -> bool {
    if set.remove(&id) {
        false
    } else {
        set.insert(id);
        true
    }
}
