use super::system::{is_desktop, output_of};
use crate::storage::{forget_desktop_key, load_desktop_key, save_desktop_key};

const GNOME: [&str; 2] = ["org.gnome.mutter", "overlay-key"];
const XFCE: [&str; 4] = ["-c", "xfce4-keyboard-shortcuts", "-p", "/commands/custom/Super_L"];
const NO_KEY: &str = "''";

#[derive(Clone, Copy)]
enum Menu {
    Gnome,
    Xfce,
}

impl Menu {
    fn find() -> Option<Self> {
        match () {
            _ if is_desktop("GNOME") => Some(Menu::Gnome),
            _ if is_desktop("XFCE") => Some(Menu::Xfce),
            _ => None,
        }
    }

    fn key(self) -> Option<String> {
        let value = match self {
            Menu::Gnome => output_of("gsettings", &["get", GNOME[0], GNOME[1]]),
            Menu::Xfce => output_of("xfconf-query", &XFCE),
        };
        value.ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty() && value != NO_KEY)
    }

    fn remove_key(self) -> Result<String, String> {
        match self {
            Menu::Gnome => output_of("gsettings", &["set", GNOME[0], GNOME[1], NO_KEY]),
            Menu::Xfce => output_of("xfconf-query", &[&XFCE[..], &["-r"]].concat()),
        }
    }

    fn set_key(self, value: &str) -> Result<String, String> {
        match self {
            Menu::Gnome => output_of("gsettings", &["set", GNOME[0], GNOME[1], value]),
            Menu::Xfce => output_of("xfconf-query", &[&XFCE[..], &["-n", "-t", "string", "-s", value]].concat()),
        }
    }
}

pub fn can_take_key() -> bool {
    Menu::find().is_some()
}

pub fn take_key() -> Result<(), String> {
    let Some((menu, old)) = Menu::find().and_then(|menu| Some((menu, menu.key()?))) else { return Ok(()) };
    save_desktop_key(&old);
    menu.remove_key().map(|_| ())
}

pub fn give_key_back() -> Result<(), String> {
    let Some((menu, old)) = Menu::find().zip(load_desktop_key()) else { return Ok(()) };
    menu.set_key(&old)?;
    forget_desktop_key();
    Ok(())
}
