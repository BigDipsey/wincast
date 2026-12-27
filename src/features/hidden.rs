use crate::core::{Action, ActionProvider, Features, Item, Services};

pub fn add(features: &mut Features) {
    features.actions(HideItem);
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

pub fn items(services: &Services) -> Vec<Item> {
    let ids: Vec<String> = services.settings.borrow().hidden().map(|path| path.display().to_string()).collect();
    let items = services.catalog.borrow().find_by_ids(&ids);
    items.into_iter().map(|item| Item { description: item.kind.info().label.to_string(), ..item }).collect()
}
