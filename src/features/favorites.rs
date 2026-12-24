use crate::core::{Action, ActionProvider, Catalog, Features, Item, Services, Shared};
use crate::storage::Settings;

const SETTING: &str = "Favorites";

pub fn add(features: &mut Features, services: &Services) {
    features.actions(FavoriteAction(Favorites::new(services)));
}

#[derive(Clone)]
pub struct Favorites {
    settings: Shared<Settings>,
    catalog: Shared<Catalog>,
}

impl Favorites {
    pub fn new(services: &Services) -> Self {
        Favorites { settings: services.settings.clone(), catalog: services.catalog.clone() }
    }

    pub fn items(&self) -> Vec<Item> {
        let mut items = self.catalog.borrow().find_by_ids(&self.ids());
        items.iter_mut().for_each(|item| item.section = "Favorites");
        items
    }

    pub fn contains(&self, item: &Item) -> bool {
        self.ids().contains(&item.id())
    }

    fn toggle(&self, item: &Item) {
        let mut ids = self.ids();
        if self.contains(item) {
            ids.retain(|id| *id != item.id());
        } else {
            ids.push(item.id());
        }
        self.settings.borrow_mut().set(SETTING, &ids.join("\n"));
    }

    fn ids(&self) -> Vec<String> {
        self.settings.borrow().get(SETTING, "").lines().map(str::to_string).collect()
    }
}

struct FavoriteAction(Favorites);

impl ActionProvider for FavoriteAction {
    fn actions(&self, item: Option<&Item>) -> Vec<Action> {
        let Some(item) = item.cloned() else { return Vec::new() };
        let favorites = self.0.clone();
        let name = if favorites.contains(&item) { "Remove from Favorites" } else { "Add to Favorites" };
        vec![Action::new(name, "star", move |launcher, _, cx| {
            favorites.toggle(&item);
            launcher.refresh(cx);
        })]
    }
}
