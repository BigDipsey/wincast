mod choices;
mod controls;
mod keys;
mod rows;
mod sections;
mod view;

use gpui_kit::Context;

use crate::core::{Action, ActionProvider, Command, Features, Item, Launcher, SETTINGS, Services, Setting};
use crate::storage;
use crate::ui::theme::*;
pub use sections::{APPEARANCE, GENERAL};
pub use view::open;

pub const SHORTCUT: &[&str] = &["Ctrl", ","];
const ESCAPE: &str = "Go one step back, or close WinCast right away";

pub fn add(features: &mut Features, services: &Services) {
    let words = "einstellungen hotkeys preferences";
    let command = Command::new(SETTINGS, ("settings", GRAY), words, |_, _, _, cx| open(GENERAL, None, cx));
    services.commands.borrow_mut().add(command.shortcut(SHORTCUT));
    features.app_actions(OpenSettings);

    let mut settings = services.setting_list.borrow_mut();
    let escape = Setting::choice("General", "Escape key", ("undo-2", GRAY), &["Go back", "Close"]);
    settings.add(escape.explain(ESCAPE));
    settings.add(Setting::action("General", "Reset learned ranking", ("rotate-ccw", ORANGE), |launcher, _| {
        launcher.services.usage.borrow_mut().clear();
        Ok(Some("Ranking reset".to_string()))
    }));
    settings.add(Setting::action("About", "Open settings folder", ("folder-open", BLUE), |_, _| {
        open::that_detached(storage::folder()).map(|()| None).map_err(|error| error.to_string())
    }));
}

struct OpenSettings;

impl ActionProvider for OpenSettings {
    fn actions(&self, _: Option<&Item>) -> Vec<Action> {
        let show = |_: &mut Launcher, _: &mut _, cx: &mut Context<Launcher>| open(GENERAL, None, cx);
        vec![Action::new(SETTINGS, "settings", show).shortcut(SHORTCUT)]
    }
}
