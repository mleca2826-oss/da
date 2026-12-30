use pumpkin_plugin_api::{
    Context, Player, Screen, Server, TextComponent,
    command::{Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    gui::Gui,
    permission::{Permission, PermissionDefault, PermissionLevel},
    text::NamedColor,
};

use crate::{
    PLUGIN_NAME, effects,
    state::{state, toggle},
};

#[derive(Clone, Copy)]
enum Action {
    Freeze,
    Unfreeze,
    InvLock,
    InvUnlock,
    Mute,
    Unmute,
    Invsee,
    Endersee,
    Vanish,
    God,
    Fly,
    Heal,
    Feed,
}

/// Who a command may be run on.
#[derive(Clone, Copy, PartialEq)]
enum Targets {
    /// `/cmd <players>`
    Required,
    /// `/cmd [players]`, defaulting to yourself
    Optional,
}

const COMMANDS: &[(&str, &str, Action, Targets)] = &[
    (
        "freeze",
        "Freeze players in place",
        Action::Freeze,
        Targets::Required,
    ),
    (
        "unfreeze",
        "Unfreeze players",
        Action::Unfreeze,
        Targets::Required,
    ),
    (
        "invlock",
        "Lock players' inventories",
        Action::InvLock,
        Targets::Required,
    ),
    (
        "invunlock",
        "Unlock players' inventories",
        Action::InvUnlock,
        Targets::Required,
    ),
    (
        "mute",
        "Stop players chatting",
        Action::Mute,
        Targets::Required,
    ),
    (
        "unmute",
        "Let players chat again",
        Action::Unmute,
        Targets::Required,
    ),
    (
        "invsee",
        "View a player's inventory",
        Action::Invsee,
        Targets::Required,
    ),
    (
        "endersee",
        "View a player's ender chest",
        Action::Endersee,
        Targets::Required,
    ),
    (
        "vanish",
        "Toggle invisibility and tab list hiding",
        Action::Vanish,
        Targets::Optional,
    ),
    (
        "god",
        "Toggle invulnerability",
        Action::God,
        Targets::Optional,
    ),
    ("fly", "Toggle flight", Action::Fly, Targets::Optional),
    (
        "heal",
        "Restore health and hunger",
        Action::Heal,
        Targets::Optional,
    ),
    ("feed", "Restore hunger", Action::Feed, Targets::Optional),
];

pub async fn register(context: &Context) -> Result<(), String> {
    for &(name, description, action, targets) in COMMANDS {
        let node = format!("{PLUGIN_NAME}:{name}");
        context.register_permission(&Permission {
            node: node.clone(),
            description: description.to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        let mut command = Command::new(&[name.to_string()], description).then(
            CommandNode::argument("targets", &ArgumentType::Players).execute(Run {
                action,
                has_argument: true,
            }),
        );
        if targets == Targets::Optional {
            command = command.execute(Run {
                action,
                has_argument: false,
            });
        }
        context.register_command(command, node).await;
    }
    Ok(())
}

fn colored(message: &str, color: NamedColor) -> TextComponent {
    TextComponent::text(message).color_named(color)
}

fn fail(message: &str) -> CommandError {
    CommandError::CommandFailed(colored(message, NamedColor::Red))
}

fn tell(player: &Player, message: &str) {
    player.send_system_message(colored(message, NamedColor::Yellow), false);
}

struct Run {
    action: Action,
    /// False for the bare form, which acts on the sender.
    has_argument: bool,
}

impl CommandHandler for Run {
    async fn handle(
        &self,
        sender: CommandSender,
        _server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        // A target that failed to resolve must never fall back to the sender.
        let targets = if self.has_argument {
            match args.get_value("targets") {
                Arg::Players(players) => players,
                _ => Vec::new(),
            }
        } else {
            let own = sender
                .as_player()
                .ok_or_else(|| fail("Name a player when running this from the console."))?;
            vec![own]
        };
        if targets.is_empty() {
            return Err(fail("No matching player is online."));
        }

        if matches!(self.action, Action::Invsee | Action::Endersee) {
            let viewer = sender
                .as_player()
                .ok_or_else(|| fail("Only a player can open inventories."))?;
            let [target] = targets.as_slice() else {
                return Err(fail("Pick exactly one player."));
            };
            if matches!(self.action, Action::Invsee) {
                open_inventory(&viewer, target).await;
            } else {
                open_ender_chest(&viewer, target).await;
            }
            return Ok(1);
        }

        // A frozen player cannot run commands, so they could not undo this.
        if matches!(self.action, Action::Freeze)
            && let Some(own) = sender.as_player()
            && targets.iter().any(|t| t.get_id() == own.get_id())
        {
            return Err(fail("You cannot freeze yourself."));
        }

        let count = targets.len() as i32;
        for target in targets {
            let message = apply(self.action, &target).await;
            sender.send_message(colored(
                &format!("{}: {message}", target.get_name()),
                NamedColor::Green,
            ));
        }
        Ok(count)
    }
}

/// Runs a non-GUI action on one player and describes what happened.
async fn apply(action: Action, target: &Player) -> &'static str {
    let id = target.get_id();
    match action {
        Action::Freeze => {
            state().frozen.insert(id);
            effects::apply_freeze(target);
            target.close_inventory().await;
            tell(target, "You have been frozen by staff. Do not log out.");
            "frozen"
        }
        Action::Unfreeze => {
            state().frozen.remove(&id);
            effects::apply_freeze(target);
            tell(target, "You have been unfrozen.");
            "unfrozen"
        }
        Action::InvLock => {
            state().inv_locked.insert(id);
            target.close_inventory().await;
            tell(target, "Your inventory has been locked.");
            "inventory locked"
        }
        Action::InvUnlock => {
            state().inv_locked.remove(&id);
            tell(target, "Your inventory has been unlocked.");
            "inventory unlocked"
        }
        Action::Mute => {
            state().muted.insert(id);
            tell(target, "You have been muted.");
            "muted"
        }
        Action::Unmute => {
            state().muted.remove(&id);
            tell(target, "You have been unmuted.");
            "unmuted"
        }
        Action::Vanish => {
            let on = toggle(&mut state().vanished, id);
            effects::apply_vanish(target);
            if on { "vanished" } else { "visible again" }
        }
        Action::God => {
            let on = toggle(&mut state().god, id);
            effects::apply_invulnerability(target);
            if on { "god mode on" } else { "god mode off" }
        }
        Action::Fly => {
            let on = toggle(&mut state().flying, id);
            effects::apply_flight(target);
            if on { "flight on" } else { "flight off" }
        }
        Action::Heal => {
            target.set_health(target.get_max_health());
            target.set_food_level(20).await;
            target.set_saturation(20.0);
            "healed"
        }
        Action::Feed => {
            target.set_food_level(20).await;
            target.set_saturation(20.0);
            "fed"
        }
        // Handled by the caller.
        Action::Invsee | Action::Endersee => "",
    }
}

/// A read-only snapshot. Rows 1-3 are the main inventory, row 4 the hotbar,
/// row 5 the armor (slots 1-4) and off hand (slot 6).
async fn open_inventory(viewer: &Player, target: &Player) {
    let title = format!("{}'s inventory", target.get_name());
    let gui = Gui::new(Screen::Generic9x5, TextComponent::text(&title));
    let inventory = target.get_inventory();

    for (index, item) in inventory
        .get_storage_contents()
        .into_iter()
        .enumerate()
        .take(36)
    {
        let slot = if index < 9 { index + 27 } else { index - 9 };
        if let Some(item) = item {
            gui.set_item(slot as u32, item).await;
        }
    }
    for (index, item) in inventory
        .get_armor_contents()
        .into_iter()
        .enumerate()
        .take(4)
    {
        if let Some(item) = item {
            gui.set_item(36 + index as u32, item).await;
        }
    }
    if let Some(item) = inventory.get_off_hand() {
        gui.set_item(41, item).await;
    }
    show_read_only(viewer, gui).await;
}

async fn open_ender_chest(viewer: &Player, target: &Player) {
    let title = format!("{}'s ender chest", target.get_name());
    let gui = Gui::new(Screen::Generic9x3, TextComponent::text(&title));

    for (slot, item) in target
        .get_ender_chest()
        .get_all_items()
        .into_iter()
        .enumerate()
        .take(27)
    {
        if let Some(item) = item {
            gui.set_item(slot as u32, item).await;
        }
    }
    show_read_only(viewer, gui).await;
}

async fn show_read_only(viewer: &Player, gui: Gui) {
    gui.set_allow_grab_items(false).await;
    gui.set_allow_put_items(false).await;
    let id = viewer.get_id();
    viewer.open_gui(gui).await;
    // Added after opening: opening closes any previous window, which clears this.
    state().viewers.insert(id);
}
