use std::path::PathBuf;

use gpui_kit::{Context, Window};

use crate::core::{
    Action, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Services, Setting, Shared, Trailing,
};
use crate::platform::{SOUND_ENDINGS, play_sound, stop_sound};
use crate::storage::{self, Settings};
use crate::ui::theme::ORANGE;

const NAME: &str = "Timer sound";
const CHOOSE: &str = "Choose Timer Sound";
const SYSTEM: &str = "System Sound";
const FOLDER: &str = "Open Sounds Folder";
const ICON: (&str, u32) = ("music", ORANGE);
const HELP: &str = if cfg!(windows) {
    "Put .mp3 or .wav files into this folder. The first 10 seconds play when a timer rings."
} else {
    "Put .mp3, .ogg or .wav files into this folder. The first 10 seconds play when a timer rings."
};

pub fn add(features: &mut Features, services: &Services) {
    let settings = services.settings.clone();
    let value = move || chosen(&settings.borrow()).map_or(SYSTEM.to_string(), |path| name(&path));
    services.setting_list.borrow_mut().add(Setting::page("Launcher", NAME, ICON, value));
    let command =
        Command::new(FOLDER, ("folder-open", ORANGE), "sound ton musik klingelton", |_, launcher, window, cx| {
            launcher.open_target(&folder(), window, cx);
        });
    let choose = Command::page(CHOOSE, ICON, "sound ton musik klingelton wecker", NAME);
    let mut commands = services.commands.borrow_mut();
    commands.add(choose.setting(super::SETTING).not_suggested());
    commands.add(command.setting(super::SETTING).not_suggested());
    features.page(SoundPage(services.settings.clone()));
    features.handler(Kind::Sound, SoundHandler);
    features.on_open(|_, _| stop_sound());
}

pub fn command_row() -> Item {
    Item { section: "Sound", can_have_hotkey: false, ..Item::builtin(Kind::Command, CHOOSE, ICON, "") }
}

pub fn chosen(settings: &Settings) -> Option<PathBuf> {
    let file = settings.get(NAME, "");
    let path = folder().join(file);
    (!file.is_empty() && path.is_file()).then_some(path)
}

fn folder() -> PathBuf {
    let folder = storage::folder().join("sounds");
    let _ = std::fs::create_dir_all(&folder);
    folder
}

fn sounds() -> Vec<PathBuf> {
    let files = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|file| file.path());
    let is_sound = |path: &PathBuf| {
        let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        SOUND_ENDINGS.contains(&ending.as_str())
    };
    let mut sounds: Vec<PathBuf> = files.filter(is_sound).collect();
    sounds.sort_by_key(|path| name(path).to_lowercase());
    sounds
}

fn name(path: &std::path::Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

struct SoundPage(Shared<Settings>);

impl Page for SoundPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn parent(&self) -> Option<&'static str> {
        Some("Settings")
    }

    fn placeholder(&self) -> &'static str {
        "Search your sounds..."
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let (query, chosen) = (query.trim().to_lowercase(), chosen(&self.0.borrow()));
        let row = |name: String, path: Option<PathBuf>| Item {
            description: if path == chosen { "Current".to_string() } else { String::new() },
            trailing: Trailing::Text,
            can_have_hotkey: false,
            ..Item::new(Kind::Sound, name, path.unwrap_or_default())
        };
        let rows = sounds().into_iter().map(|path| row(name(&path), Some(path)));
        let mut rows: Vec<Item> = std::iter::once(row(SYSTEM.to_string(), None)).chain(rows).collect();
        rows.retain(|row| row.key.contains(&query));
        let add = Item::builtin(Kind::Command, FOLDER, ("folder-open", ORANGE), "");
        rows.push(Item { section: "Add Your Own", explanation: HELP, can_have_hotkey: false, ..add });
        rows
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        stop_sound();
    }
}

struct SoundHandler;

impl ItemHandler for SoundHandler {
    fn primary(&self) -> &'static str {
        "Use Sound"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        let file = item.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        launcher.services.settings.borrow_mut().set(NAME, &file);
        if file.is_empty() {
            stop_sound()
        } else {
            play_sound(&item.path)
        }
        launcher.refresh_current(cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let is_file = item.path.file_name().is_some();
        is_file.then(|| Action::delete_file("Delete Sound", item)).into_iter().collect()
    }
}
