use gpui_kit::Context;

use crate::core::{Command, FALLBACK, Features, Item, Launcher, Page, Ranking, Services};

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
        self.commands("Suggestions", |command| command.is_suggested)
    }

    fn search(&self, query: &str) -> Vec<Item> {
        let (settings, usage) = (self.services.settings.borrow(), self.services.usage.borrow());
        let catalog = self.services.catalog.borrow();
        let mut ranking = Ranking::new(query, &usage);
        catalog.visit(&mut |item, bonus| {
            if settings.allows(item) {
                ranking.offer(item, bonus);
            }
        });
        let mut rows = catalog.answers(query);
        rows.retain(|item| settings.allows(item));
        rows.extend(ranking.finish());
        rows.extend(self.commands(FALLBACK, |command| command.is_fallback));
        rows
    }

    fn commands(&self, section: &'static str, wanted: impl Fn(&Command) -> bool) -> Vec<Item> {
        let (settings, commands) = (self.services.settings.borrow(), self.services.commands.borrow());
        let found = commands.all().iter().filter(|command| wanted(command) && settings.allows(&command.item));
        found.map(|command| Item { section, ..command.item.clone() }).collect()
    }
}
