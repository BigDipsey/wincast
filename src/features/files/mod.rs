mod index;
mod page;
mod reader;

use std::path::PathBuf;

use gpui_kit::{Context, Window};

use crate::core::{
    Action, Command, Features, Item, ItemHandler, ItemSource, Kind, Launcher, Ranking, Services, Setting, Shared,
    shared,
};
use crate::platform::user_folder;
use crate::storage::Settings;
use crate::ui::theme::*;
use index::FileIndex;
use page::FilesPage;

const SETTING: &str = "Search files";
const FOLDERS: [(&str, &str, &str); 4] = [
    ("Desktop", "Search Desktop", "monitor"),
    ("Documents", "Search Documents", "folder"),
    ("Downloads", "Search Downloads", "download"),
    ("Pictures", "Search Pictures", "image"),
];

type Files = Shared<FileIndex>;

pub fn add(features: &mut Features, services: &Services) {
    let files: Files = shared(FileIndex::default());
    let command = Command::page("Search Files", ("file-search", BLUE), "dateien suchen", page::NAME);
    services.commands.borrow_mut().add(command.setting(SETTING).fallback().suggested());
    services.catalog.borrow_mut().add(FileSource(files.clone()));
    features.page(FilesPage::new(files.clone(), services.usage.clone()));
    features.handler(Kind::File, FileHandler);

    let mut settings = services.setting_list.borrow_mut();
    settings.add(
        Setting::switch("File Search", SETTING, ("file-search", BLUE))
            .main()
            .explain("Search your own folders and see a preview"),
    );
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
        self.0.borrow().items().for_each(|item| visit(&item));
    }

    fn search(&self, ranking: &mut Ranking, is_wanted: &dyn Fn(&Item) -> bool) {
        self.0.borrow().search(ranking, is_wanted);
    }

    fn find(&self, id: &str) -> Option<Item> {
        self.0.borrow().find(id)
    }

    fn allows_hotkeys(&self) -> bool {
        false
    }
}

fn load(files: Files, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
    let folders = chosen_folders(&launcher.services.settings.borrow());
    let finding = cx.background_executor().spawn(async move { FileIndex::read(&folders) });
    cx.spawn(async move |launcher, cx| {
        *files.borrow_mut() = finding.await;
        let _ = launcher.update(cx, |launcher, cx| launcher.refresh_from_background(cx));
    })
    .detach();
}

fn chosen_folders(settings: &Settings) -> Vec<PathBuf> {
    let chosen = FOLDERS.iter().filter(|(_, setting, _)| settings.is_on(setting));
    chosen.filter_map(|(folder, ..)| user_folder(folder)).collect()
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
