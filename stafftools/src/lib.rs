//! StaffTools: moderation commands for Pumpkin servers.

mod commands;
mod effects;
mod events;
mod state;

use pumpkin_plugin_api::{Context, Plugin, PluginMetadata, Result, register_plugin, scheduler};

/// Permission nodes must be prefixed with exactly this.
pub const PLUGIN_NAME: &str = "stafftools";

struct StaffTools;

impl Plugin for StaffTools {
    fn new() -> Self {
        StaffTools
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: PLUGIN_NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["you".into()],
            description: "Freeze, invsee, invlock, vanish, mute and more".into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        events::register(&context);
        commands::register(&context).await?;

        // Potion effect changes and game mode switches can undo these, so reapply.
        scheduler::schedule_repeating_task(20, 20, |server| async move {
            for player in server.get_all_players() {
                let id = player.get_id();
                let (vanished, protected, flying) = {
                    let s = state::state();
                    (
                        s.vanished.contains(&id),
                        s.god.contains(&id) || s.frozen.contains(&id),
                        s.flying.contains(&id),
                    )
                };
                if vanished {
                    player.as_entity().set_invisible(true);
                }
                if protected {
                    effects::apply_invulnerability(&player);
                }
                if flying {
                    player.set_allow_flight(true);
                }
            }
        });
        Ok(())
    }
}

register_plugin!(StaffTools);
