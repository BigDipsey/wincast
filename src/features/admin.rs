use gpui_kit::{Context, Window};

use crate::core::{
    Action, ActionProvider, AnswerSource, Catalog, Features, Item, ItemHandler, Kind, Launcher, Ranking, Services,
    Shared,
};
use crate::platform::{find_program, start_as_admin};
use crate::storage::Usage;

const OPTION: &str = " -a";
const NAME: &str = "Run as Administrator";

pub fn add(features: &mut Features, services: &Services) {
    let source = AdminItems { catalog: services.catalog.clone(), usage: services.usage.clone() };
    services.catalog.borrow_mut().add_answers(source);
    features.handler(Kind::Admin, AdminHandler);
    features.actions(RunAsAdmin);
}

struct RunAsAdmin;

impl ActionProvider for RunAsAdmin {
    fn actions(&self, item: Option<&Item>) -> Vec<Action> {
        let Some(item) = item.filter(|item| item.can_run_as_admin).map(as_admin) else { return Vec::new() };
        vec![Action::new(NAME, "shield", move |launcher, window, cx| launcher.run(&item, window, cx))]
    }
}

struct AdminItems {
    catalog: Shared<Catalog>,
    usage: Shared<Usage>,
}

impl AnswerSource for AdminItems {
    fn answers(&self, query: &str) -> Vec<Item> {
        let Some(name) = query.trim_end().strip_suffix(OPTION) else { return Vec::new() };
        let usage = self.usage.borrow();
        let mut ranking = Ranking::new(name, &usage);
        self.catalog.borrow().visit(&mut |item, bonus| {
            if item.can_run_as_admin {
                ranking.offer(item, bonus);
            }
        });
        let (files, mut items): (Vec<_>, Vec<_>) =
            ranking.finish().into_iter().partition(|item| item.kind == Kind::File);
        items.extend(find_program(name.trim()).map(|path| Item::new(Kind::Admin, name.trim(), path)));
        items.iter().chain(&files).map(as_admin).collect()
    }
}

fn as_admin(item: &Item) -> Item {
    let admin = Item::new(Kind::Admin, item.name.clone(), item.path.clone());
    Item {
        subtitle: item.subtitle.clone(),
        icon: item.icon,
        setting: item.setting,
        has_file_icon: item.has_file_icon,
        can_have_hotkey: false,
        ..admin
    }
}

struct AdminHandler;

impl ItemHandler for AdminHandler {
    fn primary(&self) -> &'static str {
        NAME
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn counts_usage(&self) -> bool {
        true
    }

    fn run(&self, item: &Item, _: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let path = item.path.clone();
        let starting = cx.background_executor().spawn(async move { start_as_admin(&path) });
        cx.spawn_in(window, async move |launcher, cx| {
            let result = starting.await;
            let _ = launcher.update_in(cx, |launcher, window, cx| launcher.finish(result, window, cx));
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::AdminItems;
    use crate::core::{AnswerSource, Catalog, FixedItems, Item, Kind, shared};
    use crate::storage::Usage;

    fn names(query: &str) -> Vec<String> {
        let item = |kind, name, can_run_as_admin| Item { can_run_as_admin, ..Item::new(kind, name, name) };
        let app = item(Kind::App, "Google Chrome", true);
        let file = item(Kind::File, "chrome notes.txt", true);
        let command = item(Kind::Command, "Chrome Command", false);
        let mut catalog = Catalog::default();
        catalog.add(FixedItems(vec![app, file, command]));
        let source = AdminItems { catalog: shared(catalog), usage: shared(Usage::default()) };
        source.answers(query).into_iter().map(|item| item.name).collect()
    }

    #[test]
    fn finds_what_can_be_started() {
        assert_eq!(names("chrome -a"), ["Google Chrome", "chrome notes.txt"]);
    }

    #[test]
    fn needs_the_option_at_the_end() {
        assert!(names("chrome").is_empty());
        assert!(names("chrome -ab").is_empty());
    }
}
