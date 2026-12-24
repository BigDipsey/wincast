use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{Features, FixedItems, Item, ItemHandler, Kind, Launcher, Question, Services, Setting};
use crate::platform::{SystemAction, SystemControl, system_control};
use crate::ui::theme::*;

const SETTING: &str = "System actions";
const UNSAVED: &str = "Unsaved work in open apps can be lost.";

pub fn add(features: &mut Features, services: &Services) {
    let actions = ACTIONS.iter().map(|(name, icon, color, words, _)| Item {
        setting: Some(SETTING),
        ..Item::builtin(Kind::System, name, (icon, *color), words)
    });
    services.catalog.borrow_mut().add(FixedItems(actions.collect()));
    services.setting_list.borrow_mut().add(Setting::switch("Launcher", SETTING, ("power", RED)));
    features.handler(Kind::System, SystemHandler(system_control()));
}

struct SystemHandler(Rc<dyn SystemControl>);

impl ItemHandler for SystemHandler {
    fn primary(&self) -> &'static str {
        "Run"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some(action) = ACTIONS.iter().find(|row| row.0 == item.name).map(|row| row.4) else { return };
        let control = self.0.clone();
        match warning(action) {
            Some((title, message, button)) => {
                let confirm =
                    Rc::new(move |launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>| {
                        launcher.finish(control.run(action), window, cx);
                    });
                let (title, message) = (title.to_string(), message.to_string());
                launcher.ask(Question { item: item.clone(), title, message, button, confirm }, cx);
            }
            None => launcher.finish(control.run(action), window, cx),
        }
    }
}

fn warning(action: SystemAction) -> Option<(&'static str, &'static str, &'static str)> {
    match action {
        SystemAction::Restart => Some(("Restart your PC?", UNSAVED, "Restart")),
        SystemAction::ShutDown => Some(("Shut down your PC?", UNSAVED, "Shut Down")),
        SystemAction::LogOut => Some(("Log out now?", UNSAVED, "Log Out")),
        SystemAction::EmptyRecycleBin => {
            Some(("Empty the Recycle Bin?", "Everything in it is deleted for good.", "Empty"))
        }
        _ => None,
    }
}

const ACTIONS: [(&str, &str, u32, &str, SystemAction); 21] = [
    ("Lock Screen", "lock", GRAY, "sperren", SystemAction::Lock),
    ("Sleep", "moon", INDIGO, "standby schlafen energie", SystemAction::Sleep),
    ("Sleep Displays", "monitor-off", INDIGO, "bildschirm aus", SystemAction::SleepDisplays),
    ("Restart", "rotate-cw", ORANGE, "reboot neustart neu starten", SystemAction::Restart),
    ("Shut Down", "power", RED, "herunterfahren ausschalten", SystemAction::ShutDown),
    ("Log Out", "log-out", GRAY, "abmelden sign out", SystemAction::LogOut),
    ("Play / Pause", "play", PINK, "musik music media", SystemAction::PlayPause),
    ("Next Track", "skip-forward", PINK, "musik lied song", SystemAction::NextTrack),
    ("Previous Track", "skip-back", PINK, "musik lied song", SystemAction::PreviousTrack),
    ("Toggle Mute", "volume-x", RED, "stumm lautlos ton", SystemAction::ToggleMute),
    ("Turn Volume Up", "volume-2", RED, "lauter lautstärke", SystemAction::VolumeUp),
    ("Turn Volume Down", "volume-1", RED, "leiser lautstärke", SystemAction::VolumeDown),
    ("Set Volume to 0%", "volume", RED, "lautstärke", SystemAction::SetVolume(0)),
    ("Set Volume to 25%", "volume-1", RED, "lautstärke", SystemAction::SetVolume(25)),
    ("Set Volume to 50%", "volume-1", RED, "lautstärke", SystemAction::SetVolume(50)),
    ("Set Volume to 75%", "volume-2", RED, "lautstärke", SystemAction::SetVolume(75)),
    ("Set Volume to 100%", "volume-2", RED, "lautstärke", SystemAction::SetVolume(100)),
    ("Show Desktop", "monitor", BLUE, "minimize all", SystemAction::ShowDesktop),
    ("Toggle System Appearance", "sun-moon", GRAY, "dark mode light mode dunkel hell", SystemAction::ToggleAppearance),
    ("Open Recycle Bin", "trash", GRAY, "papierkorb trash", SystemAction::OpenRecycleBin),
    ("Empty Recycle Bin", "trash", RED, "papierkorb leeren trash", SystemAction::EmptyRecycleBin),
];
