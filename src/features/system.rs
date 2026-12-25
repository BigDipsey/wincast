use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{Context, Window};

use crate::core::{
    AnswerSource, Features, FixedItems, Icon, Item, ItemHandler, Kind, Launcher, Question, Services, Setting,
};
use crate::platform::{Level, SystemAction, SystemControl, system_control};
use crate::ui::theme::*;

const SETTING: &str = "System actions";
const FILLERS: [&str; 3] = ["set", "to", "auf"];
const UNTIL_HIDDEN: Duration = Duration::from_millis(300);
const UNSAVED: &str = "Unsaved work in open apps can be lost.";

pub fn add(features: &mut Features, services: &Services) {
    let actions = ACTIONS.iter().map(|(name, icon, color, words, _)| Item {
        setting: Some(SETTING),
        ..Item::builtin(Kind::System, name, (icon, *color), words)
    });
    services.catalog.borrow_mut().add(FixedItems(actions.collect()));
    services.catalog.borrow_mut().add_answers(ExactLevels);
    services.setting_list.borrow_mut().add(Setting::switch("Launcher", SETTING, ("power", RED)));
    features.handler(Kind::System, SystemHandler(system_control()));
}

struct SystemHandler(Rc<dyn SystemControl>);

impl ItemHandler for SystemHandler {
    fn primary(&self) -> &'static str {
        "Run"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some(action) = action_of(&item.name) else { return };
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
            None if needs_free_screen(action) => run_hidden(action, launcher, window, cx),
            None => launcher.finish(control.run(action), window, cx),
        }
    }
}

fn action_of(name: &str) -> Option<SystemAction> {
    ACTIONS.iter().find(|row| row.0 == name).map(|row| row.4).or_else(|| exact_level(name).map(|level| level.action))
}

fn needs_free_screen(action: SystemAction) -> bool {
    use SystemAction::*;
    matches!(action, Brightness(_) | ToggleNightLight | CaptureScreen | CaptureArea)
}

fn run_hidden(action: SystemAction, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
    launcher.hide(window);
    let timer = cx.background_executor().timer(UNTIL_HIDDEN);
    let running = cx.background_executor().spawn(async move {
        timer.await;
        system_control().run(action)
    });
    cx.spawn_in(window, async move |launcher, cx| {
        if let Err(error) = running.await {
            let _ = launcher.update_in(cx, |launcher, window, cx| {
                launcher.show(window);
                launcher.say(error, cx);
            });
        }
    })
    .detach();
}

struct ExactLevels;

impl AnswerSource for ExactLevels {
    fn answers(&self, query: &str) -> Vec<Item> {
        let level = exact_level(query).filter(|level| ACTIONS.iter().all(|row| row.4 != level.action));
        let item = level.map(|level| Item {
            setting: Some(SETTING),
            can_have_hotkey: false,
            ..Item::builtin(Kind::System, &level.name, level.icon, "")
        });
        item.into_iter().collect()
    }
}

struct ExactLevel {
    name: String,
    icon: Icon,
    action: SystemAction,
}

fn exact_level(text: &str) -> Option<ExactLevel> {
    let text = text.to_lowercase();
    let mut words = text.split_whitespace().filter(|word| !FILLERS.contains(word));
    let (what, number, None) = (words.next()?, words.next()?, words.next()) else { return None };
    let percent: usize = number.trim_end_matches('%').parse().ok().filter(|percent| *percent <= 100)?;
    let (name, icon, action) = match what {
        "volume" | "vol" | "lautstärke" => ("Volume", ("volume-2", RED), SystemAction::SetVolume(percent)),
        "brightness" | "helligkeit" => ("Brightness", ("sun", YELLOW), SystemAction::Brightness(Level::To(percent))),
        _ => return None,
    };
    Some(ExactLevel { name: format!("Set {name} to {percent}%"), icon, action })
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

const NIGHT: &str = "nighttime night time night mode nachtmodus nachtlicht blue light filter blaufilter";

const ACTIONS: [(&str, &str, u32, &str, SystemAction); 31] = [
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
    ("Turn Brightness Up", "sun", YELLOW, "heller helligkeit", SystemAction::Brightness(Level::Up)),
    ("Turn Brightness Down", "sun-dim", YELLOW, "dunkler helligkeit", SystemAction::Brightness(Level::Down)),
    ("Set Brightness to 0%", "sun-dim", YELLOW, "helligkeit", SystemAction::Brightness(Level::To(0))),
    ("Set Brightness to 25%", "sun-dim", YELLOW, "helligkeit", SystemAction::Brightness(Level::To(25))),
    ("Set Brightness to 50%", "sun-medium", YELLOW, "helligkeit", SystemAction::Brightness(Level::To(50))),
    ("Set Brightness to 75%", "sun-medium", YELLOW, "helligkeit", SystemAction::Brightness(Level::To(75))),
    ("Set Brightness to 100%", "sun", YELLOW, "helligkeit", SystemAction::Brightness(Level::To(100))),
    ("Toggle Night Light", "moon-star", ORANGE, NIGHT, SystemAction::ToggleNightLight),
    ("Take Screenshot", "camera", CYAN, "bildschirmfoto capture screen", SystemAction::CaptureScreen),
    ("Take Screenshot of an Area", "crop", CYAN, "bildschirmfoto ausschnitt snip", SystemAction::CaptureArea),
    ("Show Desktop", "monitor", BLUE, "minimize all", SystemAction::ShowDesktop),
    ("Toggle System Appearance", "sun-moon", GRAY, "dark mode light mode dunkel hell", SystemAction::ToggleAppearance),
    ("Open Recycle Bin", "trash", GRAY, "papierkorb trash", SystemAction::OpenRecycleBin),
    ("Empty Recycle Bin", "trash", RED, "papierkorb leeren trash", SystemAction::EmptyRecycleBin),
];

#[cfg(test)]
mod tests {
    use super::{ACTIONS, ExactLevels, action_of};
    use crate::core::AnswerSource;
    use crate::platform::{Level, SystemAction};

    #[test]
    fn understands_exact_levels() {
        for query in ["volume 37", "Set Volume to 37%", "lautstärke auf 37"] {
            assert_eq!(action_of(query), Some(SystemAction::SetVolume(37)), "{query}");
        }
        assert_eq!(action_of("brightness 5"), Some(SystemAction::Brightness(Level::To(5))));
        assert_eq!(ExactLevels.answers("helligkeit 42%")[0].name, "Set Brightness to 42%");
    }

    #[test]
    fn ignores_everything_else() {
        for query in ["volume", "volume 101", "volume of 37", "37", "volume 37 ml", "brightness -5", "volume 50"] {
            assert!(ExactLevels.answers(query).is_empty(), "{query}");
        }
    }

    #[test]
    fn has_every_name_once() {
        let mut names: Vec<_> = ACTIONS.iter().map(|row| row.0).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ACTIONS.len());
    }
}
