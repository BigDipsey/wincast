mod page;
mod reader;

use std::path::{Path, PathBuf};

use gpui_kit::{Context, Window};

use crate::core::{
    Action, Command, Features, Item, ItemHandler, ItemSource, Kind, Launcher, Services, Setting, Shared, shared,
};
use crate::features::walk::walk;
use crate::storage::Settings;
use crate::ui::theme::*;
use page::FilesPage;

const SETTING: &str = "Search files";
const FOLDERS: [(&str, &str, &str); 4] = [
    ("Desktop", "Search Desktop", "monitor"),
    ("Documents", "Search Documents", "folder"),
    ("Downloads", "Search Downloads", "download"),
    ("Pictures", "Search Pictures", "image"),
];

type Files = Shared<Vec<Item>>;

pub fn add(features: &mut Features, services: &Services) {
    let files: Files = shared(Vec::new());
    let command = Command::page("Search Files", ("file-search", BLUE), "dateien suchen", page::NAME);
    services.commands.borrow_mut().add(command.setting(SETTING).fallback());
    services.catalog.borrow_mut().add(FileSource(files.clone()));
    features.page(FilesPage::new(files.clone(), services.usage.clone()));
    features.handler(Kind::File, FileHandler);

    let mut settings = services.setting_list.borrow_mut();
    settings.add(Setting::switch("File Search", SETTING, ("file-search", BLUE)));
    for (_, name, icon) in FOLDERS {
        let files = files.clone();
        settings.add(Setting::switch("File Search", name, (icon, GRAY)).on_change(move |_, launcher, cx| {
            load(files.clone(), launcher, cx);
            Ok(())
        }));
    }
    features.on_start(move |launcher, cx| load(files, launcher, cx));
}

struct FileSource(Files);

impl ItemSource for FileSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item)) {
        self.0.borrow().iter().for_each(visit);
    }

    fn bonus(&self) -> i32 {
        0
    }

    fn allows_hotkeys(&self) -> bool {
        false
    }
}

fn load(files: Files, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
    let folders = chosen_folders(&launcher.services.settings.borrow());
    let finding = cx.background_executor().spawn(async move { find(&folders) });
    cx.spawn(async move |launcher, cx| {
        *files.borrow_mut() = finding.await;
        let _ = launcher.update(cx, |launcher, cx| launcher.refresh_from_background(cx));
    })
    .detach();
}

fn chosen_folders(settings: &Settings) -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("USERPROFILE") else { return Vec::new() };
    let chosen = FOLDERS.iter().filter(|(_, setting, _)| settings.is_on(setting));
    chosen.map(|(folder, ..)| Path::new(&home).join(folder)).collect()
}

fn find(folders: &[PathBuf]) -> Vec<Item> {
    folders.iter().flat_map(|folder| walk(folder)).map(|(name, path)| file(name, path)).collect()
}

fn file(name: String, path: PathBuf) -> Item {
    let subtitle = path.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
    Item {
        subtitle,
        setting: Some(SETTING),
        has_file_icon: true,
        can_have_hotkey: false,
        ..Item::new(Kind::File, name, path)
    }
}

struct FileHandler;

impl ItemHandler for FileHandler {
    fn primary(&self) -> &'static str {
        "Open File"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        launcher.open_target(&item.path, window, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        vec![Action::show_in_explorer(&item.path), Action::copy("Copy Path", item.id())]
    }
}
