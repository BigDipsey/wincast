use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{Features, FixedItems, Item, ItemHandler, Kind, Launcher, Services, Setting};
use crate::platform::{SystemSettings, system_settings};
use crate::ui::theme::*;

const SETTING: &str = if cfg!(windows) { "Windows settings" } else { "System settings" };
const SCHEME: &str = "ms-settings:";

pub fn add(features: &mut Features, services: &Services) {
    let system = system_settings();
    let pages = PAGES.iter().filter(|page| system.has(page.4)).map(|(name, icon, color, words, page)| Item {
        path: format!("{SCHEME}{page}").into(),
        setting: Some(SETTING),
        ..Item::builtin(Kind::Page, name, (icon, *color), words)
    });
    services.catalog.borrow_mut().add(FixedItems(pages.collect()));
    services.setting_list.borrow_mut().add(
        Setting::switch(
            if cfg!(windows) { "Windows Settings" } else { "System Settings" },
            SETTING,
            ("settings", GRAY),
        )
        .main()
        .explain("Open a page of the system settings by its name"),
    );
    features.handler(Kind::Page, PageHandler(system));
}

struct PageHandler(Rc<dyn SystemSettings>);

impl ItemHandler for PageHandler {
    fn primary(&self) -> &'static str {
        "Open Setting"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let id = item.id();
        let page = id.strip_prefix(SCHEME).unwrap_or(&id);
        launcher.finish(self.0.open(page), window, cx);
    }
}

const PAGES: [(&str, &str, u32, &str, &str); 24] = [
    ("Display", "monitor", BLUE, "bildschirm auflösung", "display"),
    ("Night Light", "moon", ORANGE, "nachtmodus", "nightlight"),
    ("Sound", "volume-2", RED, "ton audio lautsprecher", "sound"),
    ("Notifications", "bell", RED, "benachrichtigungen", "notifications"),
    ("Power & Battery", "battery-full", GREEN, "akku energie", "powersleep"),
    ("Storage", "hard-drive", GRAY, "speicher", "storagesense"),
    ("Bluetooth & Devices", "bluetooth", BLUE, "geräte", "bluetooth"),
    ("Printers & Scanners", "printer", GRAY, "drucker", "printers"),
    ("Mouse", "mouse", GRAY, "maus", "mousetouchpad"),
    ("Touchpad", "touchpad", GRAY, "", "devices-touchpad"),
    ("Typing", "keyboard", GRAY, "keyboard tastatur", "typing"),
    ("Wi-Fi", "wifi", BLUE, "wlan internet", "network-wifi"),
    ("Network & Internet", "globe", BLUE, "netzwerk ethernet", "network-status"),
    ("VPN", "shield-check", BLUE, "", "network-vpn"),
    ("Background", "image", CYAN, "hintergrund wallpaper", "personalization-background"),
    ("Colors", "palette", PURPLE, "farben dark mode", "colors"),
    ("Taskbar", "panel-bottom", BLUE, "", "taskbar"),
    ("Installed Apps", "layout-grid", BLUE, "programme uninstall deinstallieren", "appsfeatures"),
    ("Default Apps", "app-window", BLUE, "standard browser", "defaultapps"),
    ("Startup Apps", "rocket", ORANGE, "autostart", "startupapps"),
    ("Date & Time", "clock", GRAY, "datum uhrzeit", "dateandtime"),
    ("Language & Region", "languages", BLUE, "sprache", "regionlanguage"),
    ("Windows Update", "refresh-cw", BLUE, "", "windowsupdate"),
    ("About Your PC", "info", GRAY, "system info", "about"),
];
