use pumpkin_plugin_api::{
    Context, Player, Server, TextComponent,
    events::{
        BlockBreakEvent, BlockPlaceEvent, EntityPickupItemEvent, EventHandler, EventPriority,
        EventRef, InventoryClickEvent, InventoryCloseEvent, InventoryDragEvent, PlayerChatEvent,
        PlayerCommandPreprocessEvent, PlayerDropItemEvent, PlayerInteractEntityEvent,
        PlayerInteractEvent, PlayerJoinEvent, PlayerLeaveEvent,
    },
    text::NamedColor,
};

use crate::{effects, state::state};

/// Commands a muted player could use to get around the mute.
const CHAT_COMMANDS: &[&str] = &["me", "msg", "tell", "w", "say", "teammsg", "tm"];

pub fn register(context: &Context) {
    macro_rules! listen {
        ($($event:ty),+) => {$(
            context.register_event_handler::<$event, _>(Guard, EventPriority::Highest, true);
        )+};
    }
    listen!(
        BlockBreakEvent,
        BlockPlaceEvent,
        EntityPickupItemEvent,
        InventoryClickEvent,
        InventoryCloseEvent,
        InventoryDragEvent,
        PlayerChatEvent,
        PlayerCommandPreprocessEvent,
        PlayerDropItemEvent,
        PlayerInteractEntityEvent,
        PlayerInteractEvent,
        PlayerJoinEvent,
        PlayerLeaveEvent
    );
}

struct Guard;

fn warn(player: &Player, message: &str) {
    player.send_system_message(
        TextComponent::text(message).color_named(NamedColor::Red),
        true,
    );
}

fn is_frozen(player: &Player) -> bool {
    state().frozen.contains(&player.get_id())
}

/// Frozen players and inventory-locked players cannot move items around.
fn items_locked(player: &Player) -> bool {
    let id = player.get_id();
    let s = state();
    s.frozen.contains(&id) || s.inv_locked.contains(&id)
}

/// Declares a handler that cancels the event when `$blocked` is true.
macro_rules! cancel_when {
    ($event:ty, |$data:ident| $blocked:expr) => {
        impl EventHandler<$event> for Guard {
            async fn handle(&self, _server: Server, event: EventRef<'_, $event>) {
                let Ok(mut $data) = event.get() else { return };
                if $blocked {
                    $data.cancelled = true;
                    let _ = event.set($data);
                }
            }
        }
    };
}

cancel_when!(BlockBreakEvent, |e| e
    .player
    .as_ref()
    .is_some_and(is_frozen));
cancel_when!(BlockPlaceEvent, |e| is_frozen(&e.player));
cancel_when!(PlayerInteractEvent, |e| is_frozen(&e.player));
// Also covers attacks.
cancel_when!(PlayerInteractEntityEvent, |e| is_frozen(&e.player));
cancel_when!(PlayerDropItemEvent, |e| items_locked(&e.player));
cancel_when!(InventoryDragEvent, |e| items_locked(&e.player)
    || state().viewers.contains(&e.player.get_id()));
cancel_when!(InventoryClickEvent, |e| items_locked(&e.player)
    || state().viewers.contains(&e.player.get_id()));

impl EventHandler<EntityPickupItemEvent> for Guard {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityPickupItemEvent>) {
        let Ok(mut data) = event.get() else { return };
        let locked = server
            .get_all_players()
            .iter()
            .any(|p| p.as_entity().get_id() as i64 == i64::from(data.entity_id) && items_locked(p));
        if locked {
            data.cancelled = true;
            let _ = event.set(data);
        }
    }
}

impl EventHandler<PlayerCommandPreprocessEvent> for Guard {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerCommandPreprocessEvent>) {
        let Ok(mut data) = event.get() else { return };
        let first = data
            .command
            .trim_start_matches('/')
            .split_whitespace()
            .next();
        let name = first.map(|c| c.rsplit(':').next().unwrap_or(c).to_lowercase());

        let reason = if is_frozen(&data.player) {
            Some("You cannot use commands while frozen.")
        } else if name.is_some_and(|n| CHAT_COMMANDS.contains(&n.as_str()))
            && state().muted.contains(&data.player.get_id())
        {
            Some("You are muted.")
        } else {
            None
        };

        if let Some(reason) = reason {
            warn(&data.player, reason);
            data.cancelled = true;
            let _ = event.set(data);
        }
    }
}

impl EventHandler<PlayerChatEvent> for Guard {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(mut data) = event.get() else { return };
        if state().muted.contains(&data.player.get_id()) {
            warn(&data.player, "You are muted.");
            data.cancelled = true;
            let _ = event.set(data);
        }
    }
}

impl EventHandler<InventoryCloseEvent> for Guard {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryCloseEvent>) {
        let Ok(data) = event.get() else { return };
        state().viewers.remove(&data.player.get_id());
    }
}

/// A rejoining player gets a fresh object, so put their state back.
impl EventHandler<PlayerJoinEvent> for Guard {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerJoinEvent>) {
        let Ok(data) = event.get() else { return };
        effects::apply_freeze(&data.player);
        effects::apply_vanish(&data.player);
        effects::apply_flight(&data.player);
    }
}

impl EventHandler<PlayerLeaveEvent> for Guard {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(data) = event.get() else { return };
        state().viewers.remove(&data.player.get_id());
    }
}
