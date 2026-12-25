use std::path::{Path, PathBuf};

use super::apps::is_installed;
use super::system::output_of;
use crate::platform::Level;

const PANELS: &str = "/sys/class/backlight";
const LOWEST: usize = 1;
const SESSION: [&str; 6] = [
    "call",
    "org.freedesktop.login1",
    "/org/freedesktop/login1/session/auto",
    "org.freedesktop.login1.Session",
    "SetBrightness",
    "ssu",
];

pub fn set_brightness(level: Level) -> Result<(), String> {
    let panel = std::fs::read_dir(PANELS).ok().and_then(|mut panels| panels.next()?.ok());
    match panel {
        Some(panel) => change_panel(panel.path(), level),
        None if is_installed("ddcutil") => change_monitor(level),
        None => Err("No display with a brightness found. External ones need ddcutil".to_string()),
    }
}

fn change_panel(panel: PathBuf, level: Level) -> Result<(), String> {
    let current = read(&panel, "brightness").ok_or("The brightness is unknown")?;
    let highest = read(&panel, "max_brightness").filter(|value| *value > 0).ok_or("The brightness is unknown")?;
    let percent = level.after((current * 100).div_ceil(highest)).max(LOWEST);
    let value = (highest * percent).div_ceil(100).to_string();
    let name = panel.file_name().unwrap_or_default().to_string_lossy().into_owned();
    output_of("busctl", &[&SESSION[..], &["backlight", &name, &value]].concat()).map(|_| ())
}

fn read(panel: &Path, value: &str) -> Option<usize> {
    std::fs::read_to_string(panel.join(value)).ok()?.trim().parse().ok()
}

fn change_monitor(level: Level) -> Result<(), String> {
    let (percent, step) = (level.after(0).to_string(), Level::STEP.to_string());
    let change: &[&str] = match level {
        Level::To(_) => &[&percent],
        Level::Up => &["+", &step],
        Level::Down => &["-", &step],
    };
    output_of("ddcutil", &[&["setvcp", "10"], change].concat()).map(|_| ())
}
