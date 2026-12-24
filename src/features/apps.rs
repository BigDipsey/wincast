use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{Action, Features, Item, ItemHandler, ItemSource, Kind, Launcher, Services, Setting, Shared, shared};
use crate::features::walk::walk;
use crate::platform::{AppSwitcher, app_switcher};
use crate::ui::theme::*;

const SETTING: &str = "Search applications";
const SWITCH: &str = "Switch to open apps";

pub fn add(features: &mut Features, services: &Services) {
    let apps = shared(Vec::new());
    services.catalog.borrow_mut().add(AppSource(apps.clone()));
    let mut settings = services.setting_list.borrow_mut();
    settings.add(Setting::switch("Launcher", SETTING, ("layout-grid", BLUE)));
    settings.add(Setting::switch("Launcher", SWITCH, ("app-window", BLUE)));
    features.handler(Kind::App, AppHandler { switcher: app_switcher() });
    features.on_start(move |_, cx| load(apps, cx));
}

struct AppSource(Shared<Vec<Item>>);

impl ItemSource for AppSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item)) {
        self.0.borrow().iter().for_each(visit);
    }

    fn bonus(&self) -> i32 {
        150
    }
}

fn load(apps: Shared<Vec<Item>>, cx: &mut Context<Launcher>) {
    let finding = cx.background_executor().spawn(async { find_shortcuts() });
    cx.spawn(async move |launcher, cx| {
        let found = finding.await;
        *apps.borrow_mut() = found.clone();
        let _ = launcher.update(cx, |launcher, cx| {
            launcher.refresh_from_background(cx);
            let missing = launcher.icons.missing(&found);
            launcher.load_icons(missing, cx);
        });
    })
    .detach();
}

fn find_shortcuts() -> Vec<Item> {
    let bases = ["APPDATA", "PROGRAMDATA"].into_iter().filter_map(std::env::var_os);
    let start_menu = ["Microsoft", "Windows", "Start Menu", "Programs"];
    let folders = bases.map(|base| start_menu.iter().fold(PathBuf::from(base), |path, part| path.join(part)));
    let files = folders.flat_map(|folder| walk(&folder));
    files.filter_map(|(name, path)| Some(app(name.strip_suffix(".lnk")?, path))).collect()
}

fn app(name: &str, path: PathBuf) -> Item {
    Item { setting: Some(SETTING), has_file_icon: true, ..Item::new(Kind::App, name, path) }
}

struct AppHandler {
    switcher: Rc<dyn AppSwitcher>,
}

impl ItemHandler for AppHandler {
    fn primary(&self) -> &'static str {
        "Open Application"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let may_switch = launcher.services.settings.borrow().is_on(SWITCH);
        if may_switch && self.switcher.switch_to(&item.path) {
            return launcher.hide(window);
        }
        launcher.open_target(&item.path, window, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let mut actions = Vec::new();
        let path = item.path.clone();
        actions.push(Action::new("Open New Window", "app-window", move |launcher, window, cx| {
            launcher.services.usage.borrow_mut().add(&path);
            launcher.open_target(&path, window, cx);
        }));
        actions.extend([Action::show_in_explorer(&item.path), Action::copy("Copy Path", item.id())]);
        actions
    }
}
