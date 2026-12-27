use gpui_kit::{Context, Keystroke, Window};

use super::console::{Console, home, short, target_folder};
use super::{ICON, SETTING, shells};
use crate::core::{Action, Item, ItemHandler, Kind, Launcher, Page, Trailing};
use crate::storage::ShellCommand;

pub const NAME: &str = "Run Command";
const RUN: &str = "Run Command";
const RECENT: &str = "Recent";
const OPEN: &str = "Terminal";
const ADMIN_KEYS: &[&str] = &["Ctrl", "Shift", "Enter"];

pub struct RunPage(pub Console);

impl Page for RunPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> String {
        self.0.shell().name.to_string()
    }

    fn placeholder(&self) -> &'static str {
        "Type a command, Tab changes the shell..."
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn prefix(&self) -> Option<&'static str> {
        Some(">")
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let query = query.trim();
        let typed = self.0.command(query);
        let wanted = query.to_lowercase();
        let recent = self.0.recent().into_iter().filter(|recent| *recent != typed);
        let recent = recent.filter(|recent| recent.command.to_lowercase().contains(&wanted));
        let recent = recent.map(|recent| row(&recent, RECENT));
        if query.is_empty() {
            return recent.chain([row(&typed, OPEN)]).collect();
        }
        [row(&typed, RUN)].into_iter().chain(recent).collect()
    }

    fn key(
        &self,
        stroke: &Keystroke,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) -> bool {
        let is_admin = stroke.key == "enter" && stroke.modifiers.control && stroke.modifiers.shift;
        if let Some(command) = launcher.current().filter(|_| is_admin).and_then(command_of) {
            self.0.start(&command, true, launcher, window, cx);
            return true;
        }
        if stroke.key == "tab" {
            *self.0.draft.borrow_mut() = launcher.query(cx);
            launcher.go_to(shells::NAME, String::new(), window, cx);
            return true;
        }
        false
    }
}

pub fn row(command: &ShellCommand, section: &'static str) -> Item {
    let home = home();
    let target = target_folder(&command.command, &command.folder, &home);
    let place = match &target {
        Some(target) if !target.is_dir() => "This folder does not exist".to_string(),
        _ => format!("{} \u{b7} {}", command.shell, short(target.as_ref().unwrap_or(&command.folder), &home)),
    };
    let name = if command.command.is_empty() { format!("Open {}", command.shell) } else { command.command.clone() };
    let path = serde_json::to_string(command).unwrap_or_default();
    Item {
        section,
        icon: ICON,
        description: place,
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::ShellCommand, name, path)
    }
}

fn command_of(item: &Item) -> Option<ShellCommand> {
    serde_json::from_str(item.path.to_str()?).ok()
}

pub struct RunHandler(pub Console);

impl ItemHandler for RunHandler {
    fn primary(&self) -> &'static str {
        "Run in Terminal"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        if let Some(command) = command_of(item) {
            self.0.start(&command, false, launcher, window, cx);
        }
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let Some(command) = command_of(item) else { return Vec::new() };
        let (console, admin) = (self.0.clone(), command.clone());
        let run = Action::new("Run as Admin", "shield", move |launcher, window, cx| {
            console.start(&admin, true, launcher, window, cx);
        });
        let mut actions = vec![run.shortcut(ADMIN_KEYS)];
        if !command.command.is_empty() {
            actions.push(Action::copy("Copy Command", command.command.clone()));
        }
        if item.section == RECENT {
            let console = self.0.clone();
            let remove = Action::new("Remove from Recent", "trash", move |launcher, _, cx| {
                console.forget(&command);
                launcher.refresh(cx);
            });
            actions.push(remove.destructive());
        }
        actions
    }
}
