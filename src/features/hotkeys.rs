use crate::core::{Action, ActionProvider, Features, Item, Kind, Services};
use crate::features::settings::{GENERAL, open};
use crate::platform::{Hotkeys, LAUNCHER, pretty_keys};
use crate::ui::theme::GRAY;

const MOST_ROWS: usize = 60;

pub fn add(features: &mut Features) {
    features.actions(SetHotkey);
}

pub fn items(services: &Services, query: &str, is_wanted: &dyn Fn(&Item) -> bool) -> Vec<Item> {
    let hotkeys = services.hotkeys.borrow();
    let mut rows = Vec::new();
    services.catalog.borrow().visit_with_hotkeys(&mut |item| {
        if item.key.contains(query) && is_wanted(item) {
            rows.push(with_keys(item, &hotkeys));
        }
    });
    rows.sort_by_key(|row| row.description.is_empty());
    rows.truncate(MOST_ROWS);
    rows
}

pub fn launcher(services: &Services) -> Item {
    with_keys(&Item::builtin(Kind::Command, LAUNCHER, ("search", GRAY), ""), &services.hotkeys.borrow())
}

fn with_keys(item: &Item, hotkeys: &Hotkeys) -> Item {
    Item { description: hotkeys.of(&item.name).map(pretty_keys).unwrap_or_default(), ..item.clone() }
}

struct SetHotkey;

impl ActionProvider for SetHotkey {
    fn actions(&self, item: Option<&Item>) -> Vec<Action> {
        let Some(name) = item.filter(|item| item.can_have_hotkey).map(|item| item.name.clone()) else {
            return Vec::new();
        };
        vec![Action::new("Set Hotkey", "keyboard", move |_, _, cx| open(GENERAL, Some(name.clone()), cx))]
    }
}
