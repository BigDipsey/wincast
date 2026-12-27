mod card;
mod options;

use std::cell::Cell;

use gpui_kit::{App, Context};

use crate::core::{Action, ActionProvider, Command, Features, Item, Launcher, Services, Setting};
use crate::features::settings::{APPEARANCE, open};
use crate::storage::{Look, load_look, look_changed, look_file, save_look};
use crate::ui::theme::{ORANGE, PINK, load_theme};

pub use card::theme_card;
pub use options::{LookOption, OPTIONS};

const SECTION: &str = "Appearance";
const EDIT: &str = "Edit Theme";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::new(EDIT, ("palette", PINK), "farben colors design aussehen", |_, launcher, window, cx| {
        let result = edit();
        launcher.finish(result, window, cx);
    });
    services.commands.borrow_mut().add(command);

    let mut settings = services.setting_list.borrow_mut();
    features.app_actions(ChangeTheme);
    settings.add(Setting::action(SECTION, "Edit theme file", ("file-pen", PINK), |_, _| edit().map(|()| None)));
    settings.add(Setting::action(SECTION, "Reset theme", ("rotate-ccw", ORANGE), |_, cx| {
        save_look(&Look::default());
        load_theme(cx).map(|()| Some("Theme reset".to_string()))
    }));

    let seen = Cell::new(None);
    features.on_open(move |launcher, cx| {
        let changed = look_changed();
        if seen.replace(changed) != changed {
            reload(launcher, cx);
        }
    });
}

struct ChangeTheme;

impl ActionProvider for ChangeTheme {
    fn actions(&self, _: Option<&Item>) -> Vec<Action> {
        vec![Action::new("Change Theme", "palette", |_, _, cx| open(APPEARANCE, None, cx))]
    }
}

pub fn apply(option: &LookOption, value: &str, cx: &mut App) -> Result<(), String> {
    let mut look = load_look()?;
    option.change(&mut look, value);
    save_look(&look);
    load_theme(cx)
}

fn reload(launcher: &mut Launcher, cx: &mut Context<Launcher>) {
    match load_theme(cx) {
        Ok(()) => cx.notify(),
        Err(error) => launcher.say(error, cx),
    }
}

fn edit() -> Result<(), String> {
    let file = look_file();
    if !file.exists() {
        save_look(&Look::default());
    }
    open::that_detached(file).map_err(|error| format!("Could not open it: {error}"))
}
