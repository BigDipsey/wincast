use gpui_kit::Context;

use crate::core::{Features, Item, Launcher, Page, Ranking, Services};

pub fn add(features: &mut Features, services: &Services) {
    features.page(HomePage { services: services.clone() });
}

struct HomePage {
    services: Services,
}

impl Page for HomePage {
    fn name(&self) -> &'static str {
        "Home"
    }

    fn placeholder(&self) -> &'static str {
        "Search for apps and commands..."
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        if query.trim().is_empty() { self.start() } else { self.search(query) }
    }
}

impl HomePage {
    fn start(&self) -> Vec<Item> {
        Vec::new()
    }

    fn search(&self, query: &str) -> Vec<Item> {
        let usage = self.services.usage.borrow();
        let catalog = self.services.catalog.borrow();
        let mut ranking = Ranking::new(query, &usage);
        catalog.visit(&mut |item, bonus| {
            ranking.offer(item, bonus);
        });
        ranking.finish()
    }
}
