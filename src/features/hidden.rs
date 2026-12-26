use gpui_kit::{Context, Window};

use crate::core::{
    Action, ActionProvider, Catalog, Features, Item, ItemHandler, Kind, Launcher, Page, Services, Setting, Shared,
    Trailing,
};
use crate::storage::Settings;
use crate::ui::theme::GRAY;

const NAME: &str = "Hidden items";

pub fn add(features: &mut Features, services: &Services) {
    let settings = services.settings.clone();
    let value = move || settings.borrow().hidden().count().to_string();
    services.setting_list.borrow_mut().add(Setting::page("Launcher", NAME, ("eye-off", GRAY), value));
    features.actions(HideItem);
    features.page(HiddenPage { settings: services.settings.clone(), catalog: services.catalog.clone() });
    features.handler(Kind::Hidden, HiddenHandler);
}

struct HideItem;

impl ActionProvider for HideItem {
    fn actions(&self, item: Option<&Item>) -> Vec<Action> {
        let Some(item) = item.cloned() else { return Vec::new() };
        vec![Action::new("Hide from WinCast", "eye-off", move |launcher, _, cx| {
            launcher.services.settings.borrow_mut().hide(&item.path);
            launcher.refresh(cx);
            launcher.say(format!("{} is hidden. Bring it back in the settings", item.name), cx);
        })]
    }
}

struct HiddenPage {
    settings: Shared<Settings>,
    catalog: Shared<Catalog>,
}

impl Page for HiddenPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn parent(&self) -> Option<&'static str> {
        Some("Settings")
    }

    fn placeholder(&self) -> &'static str {
        "Search hidden items..."
    }

    fn empty_text(&self, _: &str) -> &'static str {
        "Nothing is hidden. Use Ctrl+K on an item to hide it"
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let query = query.trim().to_lowercase();
        let ids: Vec<String> = self.settings.borrow().hidden().map(|path| path.display().to_string()).collect();
        let mut items = self.catalog.borrow().find_by_ids(&ids);
        items.retain(|item| item.key.contains(&query));
        items.iter().map(row).collect()
    }
}

fn row(item: &Item) -> Item {
    Item {
        icon: item.icon,
        has_file_icon: item.has_file_icon,
        subtitle: item.subtitle.clone(),
        description: item.kind.info().label.to_string(),
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::Hidden, item.name.clone(), item.path.clone())
    }
}

struct HiddenHandler;

impl ItemHandler for HiddenHandler {
    fn primary(&self) -> &'static str {
        "Show Again"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        launcher.services.settings.borrow_mut().show_again(&item.path);
        launcher.refresh(cx);
    }
}
