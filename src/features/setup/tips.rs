use crate::core::Icon;
use crate::platform::{Hotkeys, pretty_keys};
use crate::ui::theme::{BLUE, CYAN, GREEN, ORANGE, RED, YELLOW};

pub struct Tip {
    pub icon: Icon,
    pub text: &'static str,
    pub result: &'static str,
}

pub const TIPS: [Tip; 7] = [
    Tip { icon: ("calculator", ORANGE), text: "128 * 7", result: "896" },
    Tip { icon: ("ruler", ORANGE), text: "5 km to mi", result: "3.10685596 mi" },
    Tip { icon: ("volume-2", RED), text: "volume 40", result: "Sets the volume" },
    Tip { icon: ("unplug", CYAN), text: "port 3000", result: "Shows and ends what uses it" },
    Tip { icon: ("globe", BLUE), text: "s weather", result: "Searches the web" },
    Tip { icon: ("clipboard-list", RED), text: "c + Space", result: "Everything you copied" },
    Tip { icon: ("face-slightly-smiling", YELLOW), text: "e heart", result: "Finds emoji" },
];

pub struct Favorite {
    pub icon: Icon,
    pub name: &'static str,
    pub help: &'static str,
    keys: &'static str,
}

pub const FAVORITES: [Favorite; 4] = [
    Favorite {
        icon: ("clipboard-list", RED),
        name: "Clipboard History",
        help: "Paste something you copied earlier",
        keys: "alt+shift+v",
    },
    Favorite {
        icon: ("crop", CYAN),
        name: "Take Screenshot of an Area",
        help: "Copy a part of the screen",
        keys: "alt+shift+s",
    },
    Favorite {
        icon: ("activity", GREEN),
        name: "System",
        help: "See ports and programs, and end them",
        keys: "alt+shift+p",
    },
    Favorite {
        icon: ("face-slightly-smiling", YELLOW),
        name: "Search Emoji & Symbols",
        help: "Paste an emoji into any text",
        keys: "alt+shift+e",
    },
];

impl Favorite {
    pub fn is_on(&self, hotkeys: &Hotkeys) -> bool {
        hotkeys.of(self.name).is_some()
    }

    pub fn keys(&self, hotkeys: &Hotkeys) -> String {
        pretty_keys(hotkeys.of(self.name).unwrap_or(self.keys))
    }

    pub fn change(&self, hotkeys: &mut Hotkeys) -> Result<(), String> {
        let new = (!self.is_on(hotkeys)).then(|| self.keys.to_string());
        hotkeys.set(self.name, new)
    }
}
