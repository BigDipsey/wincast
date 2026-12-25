mod options;
mod page;

use std::cell::Cell;

use gpui_kit::Context;

use crate::core::{Action, ActionProvider, Command, Features, Item, Kind, Launcher, Services, Setting};
use crate::storage::{Look, look_changed, look_file, save_look};
use crate::ui::theme::{ORANGE, PINK, load_theme, look};
use page::{ChoiceHandler, OptionPage};

pub use options::{LookOption, OPTIONS, palette_colors};
pub use page::apply;

const SECTION: &str = "Appearance";
const EDIT: &str = "Edit Theme";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::new(EDIT, ("palette", PINK), "farben colors design aussehen", |_, launcher, window, cx| {
        let result = edit();
        launcher.finish(result, window, cx);
    });
    services.commands.borrow_mut().add(command.not_suggested());

    let mut settings = services.setting_list.borrow_mut();
    for option in &OPTIONS {
        settings.add(Setting::page(SECTION, option.name, (option.icon, PINK), || option.label(&look())));
        features.page(OptionPage(option));
    }
    features.handler(Kind::Look, ChoiceHandler);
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
        vec![Action::new("Change Theme", "palette", |launcher, window, cx| {
            launcher.go_to(OPTIONS[0].name, String::new(), window, cx);
        })]
    }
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
