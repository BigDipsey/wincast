use super::apps::{is_installed, start_program};
use crate::platform::SystemSettings;

pub struct LinuxSettings {
    program: &'static str,
    pages: &'static [(&'static str, &'static str)],
}

impl LinuxSettings {
    pub fn detect() -> Self {
        let is_kde = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktop| desktop.contains("KDE"));
        let choices = if is_kde { [KDE, GNOME] } else { [GNOME, KDE] };
        let found = choices.into_iter().find(|(program, _)| is_installed(program));
        let (program, pages) = found.unwrap_or(("", &[]));
        LinuxSettings { program, pages }
    }

    fn target(&self, page: &str) -> Option<&'static str> {
        self.pages.iter().find(|(name, _)| *name == page).map(|(_, target)| *target)
    }
}

impl SystemSettings for LinuxSettings {
    fn has(&self, page: &str) -> bool {
        self.target(page).is_some()
    }

    fn open(&self, page: &str) -> Result<(), String> {
        let target = self.target(page).ok_or("This page does not exist here")?;
        start_program(self.program, &[target.to_string()], "")
    }
}

const GNOME: (&str, &[(&str, &str)]) = (
    "gnome-control-center",
    &[
        ("display", "display"),
        ("nightlight", "display"),
        ("sound", "sound"),
        ("notifications", "notifications"),
        ("powersleep", "power"),
        ("bluetooth", "bluetooth"),
        ("printers", "printers"),
        ("mousetouchpad", "mouse"),
        ("devices-touchpad", "mouse"),
        ("typing", "keyboard"),
        ("network-wifi", "wifi"),
        ("network-status", "network"),
        ("network-vpn", "network"),
        ("personalization-background", "background"),
        ("colors", "background"),
        ("appsfeatures", "applications"),
        ("dateandtime", "system"),
        ("regionlanguage", "system"),
        ("about", "system"),
    ],
);

const KDE: (&str, &[(&str, &str)]) = (
    "systemsettings",
    &[
        ("display", "kcm_kscreen"),
        ("nightlight", "kcm_nightlight"),
        ("sound", "kcm_pulseaudio"),
        ("notifications", "kcm_notifications"),
        ("powersleep", "kcm_powerdevilprofilesconfig"),
        ("bluetooth", "kcm_bluetooth"),
        ("printers", "kcm_printer_manager"),
        ("mousetouchpad", "kcm_mouse"),
        ("devices-touchpad", "kcm_touchpad"),
        ("typing", "kcm_keyboard"),
        ("network-wifi", "kcm_networkmanagement"),
        ("network-status", "kcm_networkmanagement"),
        ("network-vpn", "kcm_networkmanagement"),
        ("personalization-background", "kcm_wallpaper"),
        ("colors", "kcm_colors"),
        ("defaultapps", "kcm_componentchooser"),
        ("startupapps", "kcm_autostart"),
        ("dateandtime", "kcm_clock"),
        ("regionlanguage", "kcm_regionandlang"),
        ("windowsupdate", "kcm_updates"),
        ("about", "kcm_about-distro"),
    ],
);
