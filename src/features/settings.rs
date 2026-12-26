use gpui_kit::{Context, Window};

use crate::core::{
    Action, ActionProvider, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Services, Setting, SettingList,
    Shared,
};
use crate::storage;
use crate::ui::theme::*;

const NAME: &str = "WinCast Settings";
const PAGE: &str = "Settings";
pub const SHORTCUT: &[&str] = &["Ctrl", ","];
const ESCAPE: &str = "Go back leaves one step at a time, Close hides WinCast right away. Backspace in an empty search \
                      always goes back one step.";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page(NAME, ("settings", GRAY), "einstellungen hotkeys preferences", PAGE);
    services.commands.borrow_mut().add(command.shortcut(SHORTCUT));
    features.page(SettingsPage(services.setting_list.clone()));
    features.app_actions(OpenSettings);
    features.handler(Kind::Setting, SettingHandler(services.setting_list.clone()));

    let mut settings = services.setting_list.borrow_mut();
    let escape = Setting::choice("General", "Escape key", ("undo-2", GRAY), &["Go back", "Close"]);
    settings.add(escape.explain(ESCAPE));
    settings.add(Setting::action("General", "Reset learned ranking", ("rotate-ccw", ORANGE), |launcher, _| {
        launcher.services.usage.borrow_mut().clear();
        Ok(Some("Ranking reset".to_string()))
    }));
    settings.add(Setting::action("Files", "Open settings folder", ("folder-open", BLUE), |_, _| {
        open::that_detached(storage::folder()).map(|()| None).map_err(|error| error.to_string())
    }));
}

struct OpenSettings;

impl ActionProvider for OpenSettings {
    fn actions(&self, _: Option<&Item>) -> Vec<Action> {
        let open =
            Action::new(NAME, "settings", |launcher, window, cx| launcher.go_to(PAGE, String::new(), window, cx));
        vec![open.shortcut(SHORTCUT)]
    }
}

struct SettingsPage(Shared<SettingList>);

impl Page for SettingsPage {
    fn name(&self) -> &'static str {
        PAGE
    }

    fn placeholder(&self) -> &'static str {
        "Search settings and apps..."
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        self.0.borrow().rows(query)
    }

    fn follows_background_changes(&self) -> bool {
        false
    }
}

struct SettingHandler(Shared<SettingList>);

impl ItemHandler for SettingHandler {
    fn primary(&self) -> &'static str {
        "Change"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some(setting) = self.0.borrow().get(&item.name) else { return };
        if setting.is_page() {
            return launcher.go_to(setting.name, String::new(), window, cx);
        }
        let result = setting.change(true, launcher, cx);
        launcher.refresh_and_select(|row| row.kind == Kind::Setting && row.name == item.name, cx);
        if let Some(notice) = result.unwrap_or_else(Some) {
            launcher.say(notice, cx);
        }
    }
}
