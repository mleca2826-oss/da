//! Pushes the stored state onto a live player.

use pumpkin_plugin_api::{Player, common::GameMode};

use crate::state::state;

fn creative_like(player: &Player) -> bool {
    matches!(
        player.get_gamemode(),
        GameMode::Creative | GameMode::Spectator
    )
}

pub fn apply_freeze(player: &Player) {
    let frozen = state().frozen.contains(&player.get_id());
    player.set_movement_locked(frozen);
    apply_invulnerability(player);
}

/// Frozen and god-mode players take no damage.
pub fn apply_invulnerability(player: &Player) {
    let id = player.get_id();
    let protected = {
        let s = state();
        s.god.contains(&id) || s.frozen.contains(&id)
    };
    // Do not strip the invulnerability that creative and spectator already have.
    player.set_invulnerable(protected || creative_like(player));
}

pub fn apply_vanish(player: &Player) {
    let vanished = state().vanished.contains(&player.get_id());
    player.as_entity().set_invisible(vanished);
    player.set_tab_list_listed(!vanished);
}

pub fn apply_flight(player: &Player) {
    let flying = state().flying.contains(&player.get_id());
    let allowed = flying || creative_like(player);
    player.set_allow_flight(allowed);
    if !allowed {
        player.set_flying(false);
    }
}
