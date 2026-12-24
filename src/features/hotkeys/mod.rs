mod recorder;

use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{
    Action, ActionProvider, Catalog, Features, Item, ItemHandler, Kind, Launcher, Services, SettingRows, Shared,
    Trailing,
};
use crate::platform::{Hotkeys, LAUNCHER, pretty_keys};
use crate::ui::theme::GRAY;
use recorder::Recorder;

const MOST_ROWS: usize = 60;

pub fn add(features: &mut Features, services: &Services) {
    features.handler(Kind::Hotkey, HotkeyHandler);
    features.actions(SetHotkey);
    let rows = HotkeyRows { catalog: services.catalog.clone(), hotkeys: services.hotkeys.clone() };
    services.setting_list.borrow_mut().add_rows(rows);
}

struct HotkeyRows {
    catalog: Shared<Catalog>,
    hotkeys: Shared<Hotkeys>,
}

impl SettingRows for HotkeyRows {
    fn rows(&self, query: &str) -> Vec<Item> {
        let hotkeys = self.hotkeys.borrow();
        let mut rows = Vec::new();
        let mut add = |item: &Item| {
            if !item.key.contains(query) && !"hotkeys".starts_with(query) {
                return;
            }
            let mut row = Item::new(Kind::Hotkey, item.name.clone(), item.path.clone());
            row.description = hotkeys.of(&item.name).map(pretty_keys).unwrap_or_default();
            row.icon = item.icon;
            row.has_file_icon = item.has_file_icon;
            row.trailing = Trailing::Keys;
            rows.push(row);
        };
        add(&Item::builtin(Kind::Hotkey, LAUNCHER, ("search", GRAY), ""));
        self.catalog.borrow().visit_with_hotkeys(&mut add);
        rows.sort_by_key(|row| (row.name != LAUNCHER, row.description.is_empty()));
        rows.truncate(MOST_ROWS);
        rows
    }
}

struct HotkeyHandler;

impl ItemHandler for HotkeyHandler {
    fn primary(&self) -> &'static str {
        "Set Hotkey"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        let recorder = Recorder::start(&item.name, launcher.services.hotkeys.clone());
        launcher.say(recorder.hint(), cx);
        launcher.start_capture(Rc::new(recorder));
    }
}

struct SetHotkey;

impl ActionProvider for SetHotkey {
    fn actions(&self, item: Option<&Item>) -> Vec<Action> {
        let Some(name) = item.filter(|item| item.can_have_hotkey).map(|item| item.name.clone()) else {
            return Vec::new();
        };
        vec![Action::new("Set Hotkey", "keyboard", move |launcher, window, cx| {
            launcher.go_to("Settings", name.clone(), window, cx);
            launcher.refresh_and_select(|row| row.kind == Kind::Hotkey && row.name == name, cx);
            launcher.submit(window, cx);
        })]
    }
}
