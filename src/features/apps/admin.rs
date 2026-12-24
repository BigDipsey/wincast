use gpui_kit::{Context, Window};

use crate::core::{Action, AnswerSource, Features, Item, ItemHandler, Kind, Launcher, Ranking, Services, Shared};
use crate::platform::start_as_admin;
use crate::storage::Usage;

const OPTION: &str = " -a";
const NAME: &str = "Run as Administrator";

pub fn add(features: &mut Features, services: &Services, apps: Shared<Vec<Item>>) {
    services.catalog.borrow_mut().add_answers(AdminApps { apps, usage: services.usage.clone() });
    features.handler(Kind::AdminApp, AdminHandler);
}

pub fn action(item: &Item) -> Action {
    let item = as_admin(item);
    Action::new(NAME, "shield", move |launcher, window, cx| launcher.run(&item, window, cx))
}

struct AdminApps {
    apps: Shared<Vec<Item>>,
    usage: Shared<Usage>,
}

impl AnswerSource for AdminApps {
    fn answers(&self, query: &str) -> Vec<Item> {
        let Some(name) = query.trim_end().strip_suffix(OPTION) else { return Vec::new() };
        let usage = self.usage.borrow();
        let mut ranking = Ranking::new(name, &usage);
        self.apps.borrow().iter().for_each(|app| ranking.offer(app, 0));
        ranking.finish().iter().map(as_admin).collect()
    }
}

fn as_admin(app: &Item) -> Item {
    let admin = Item::new(Kind::AdminApp, app.name.clone(), app.path.clone());
    Item { setting: app.setting, has_file_icon: app.has_file_icon, can_have_hotkey: false, ..admin }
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
    use super::AdminApps;
    use crate::core::{AnswerSource, Item, Kind, shared};
    use crate::storage::Usage;

    #[test]
    fn needs_the_option_at_the_end() {
        let apps = ["Google Chrome", "Notepad"].map(|name| Item::new(Kind::App, name, name));
        let source = AdminApps { apps: shared(apps.to_vec()), usage: shared(Usage::default()) };
        let names = |query| source.answers(query).into_iter().map(|item| item.name).collect::<Vec<_>>();
        assert_eq!(names("chrome -a"), ["Google Chrome"]);
        assert!(names("chrome").is_empty());
        assert!(names("chrome -ab").is_empty());
    }
}
