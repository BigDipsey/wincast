use gpui_kit::{Context, Keystroke, Window};

use super::console::Console;
use super::place::{short, target_folder};
use super::{ICON, SETTING, shells};
use crate::core::{Action, Item, ItemHandler, Kind, Launcher, Page, Reveal, Shared, Trailing, shared};
use crate::platform::home_folder;
use crate::storage::ShellCommand;

pub const NAME: &str = "Run Command";
const RUN: &str = "Run Command";
const SUGGESTIONS: &str = "Suggestions";
const RECENT: &str = "Recent";
const OPEN: &str = "Terminal";
const ADMIN_KEYS: &[&str] = &["Ctrl", "Shift", "Enter"];
const SHELL_KEYS: &[&str] = &["Shift", "Tab"];

#[derive(Clone)]
struct Cycle {
    typed: String,
    shown: String,
}

pub struct RunPage {
    console: Console,
    cycle: Shared<Option<Cycle>>,
}

impl RunPage {
    pub fn new(console: Console) -> Self {
        RunPage { console, cycle: shared(None) }
    }

    fn fill_in(&self, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let text = launcher.query(cx);
        let cycle = self.cycle.borrow().clone().filter(|cycle| cycle.shown == text);
        let typed = cycle.as_ref().map_or(text, |cycle| cycle.typed.clone());
        let start = typed.trim().to_lowercase();
        let places = |section: &str| -> Vec<usize> {
            let rows = launcher.results.iter().enumerate().filter(|(_, item)| item.section == section);
            rows.filter(|(_, item)| item.name.to_lowercase().starts_with(&start)).map(|(at, _)| at).collect()
        };
        let suggestions = places(SUGGESTIONS);
        let places = if suggestions.is_empty() { places(RECENT) } else { suggestions };
        let at = places.iter().position(|place| *place == launcher.selected);
        let is_shown = cycle.is_some_and(|cycle| launcher.current().is_some_and(|item| item.name == cycle.shown));
        let next = at.map_or(0, |at| if is_shown { (at + 1) % places.len() } else { at });
        let Some(place) = places.get(next).copied() else { return };
        let line = launcher.results[place].name.clone();
        if places.len() == 1 {
            let end = if line.ends_with(['/', '\\']) { "" } else { " " };
            launcher.set_text(format!("{line}{end}"), window, cx);
            return launcher.refresh(cx);
        }
        *self.cycle.borrow_mut() = Some(Cycle { typed, shown: line.clone() });
        launcher.set_text(line, window, cx);
        launcher.refresh(cx);
        launcher.selected = place;
        launcher.reveal = Reveal::Jump;
    }
}

impl Page for RunPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> String {
        self.console.shell().name.to_string()
    }

    fn placeholder(&self) -> &'static str {
        "Type a command..."
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &[">"]
    }

    fn find(&self, text: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let cycle = self.cycle.take().filter(|cycle| cycle.shown == text);
        *self.cycle.borrow_mut() = cycle.clone();
        let text = cycle.as_ref().map_or(text, |cycle| &cycle.typed);
        let query = text.trim();
        let typed = self.console.command(query);
        let wanted = query.to_lowercase();
        let recent = self.console.recent().into_iter().filter(|recent| *recent != typed);
        let recent = recent.filter(|recent| recent.command.to_lowercase().contains(&wanted));
        let recent = recent.map(|recent| row(&recent, RECENT));
        if query.is_empty() {
            return recent.chain([row(&typed, OPEN)]).collect();
        }
        let suggestions = self.console.complete(text).into_iter().map(|suggestion| row(&suggestion, SUGGESTIONS));
        [row(&typed, RUN)].into_iter().chain(suggestions).chain(recent).collect()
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
            self.console.start(&command, true, launcher, window, cx);
            return true;
        }
        match (stroke.key.as_str(), stroke.modifiers.shift) {
            ("tab", true) => choose_shell(&self.console, launcher, window, cx),
            ("tab", false) => self.fill_in(launcher, window, cx),
            _ => return false,
        }
        true
    }
}

fn choose_shell(console: &Console, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
    *console.draft.borrow_mut() = launcher.query(cx);
    launcher.go_to(shells::NAME, String::new(), window, cx);
}

pub fn row(command: &ShellCommand, section: &'static str) -> Item {
    let home = home_folder();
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
        let console = self.0.clone();
        let shell = Action::new("Change Shell", "square-terminal", move |launcher, window, cx| {
            choose_shell(&console, launcher, window, cx);
        });
        let mut actions = vec![run.shortcut(ADMIN_KEYS), shell.shortcut(SHELL_KEYS)];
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
