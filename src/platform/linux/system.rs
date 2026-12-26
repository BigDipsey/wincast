use std::io::ErrorKind;
use std::process::{Command, Stdio};

use super::apps::is_installed;
use super::brightness::set_brightness;
use super::night_light::toggle_night_light;
use super::screenshot::capture;
use super::x11::desktop;
use crate::platform::{SystemAction, SystemControl};

const SINK: &str = "@DEFAULT_AUDIO_SINK@";
const OLD_SINK: &str = "@DEFAULT_SINK@";
const SCHEME: [&str; 2] = ["org.gnome.desktop.interface", "color-scheme"];

pub struct LinuxSystem;

impl SystemControl for LinuxSystem {
    fn run(&self, action: SystemAction) -> Result<(), String> {
        match action {
            SystemAction::Lock => run_first(&[&["loginctl", "lock-session"], &["xdg-screensaver", "lock"]]),
            SystemAction::Sleep => run_first(&[&["systemctl", "suspend"]]),
            SystemAction::SleepDisplays => run_first(&[&["xset", "dpms", "force", "off"]]),
            SystemAction::Restart => run_first(&[&["systemctl", "reboot"]]),
            SystemAction::ShutDown => run_first(&[&["systemctl", "poweroff"]]),
            SystemAction::LogOut => log_out(),
            SystemAction::PlayPause => run_first(&[&["playerctl", "play-pause"]]),
            SystemAction::NextTrack => run_first(&[&["playerctl", "next"]]),
            SystemAction::PreviousTrack => run_first(&[&["playerctl", "previous"]]),
            SystemAction::ToggleMute => {
                run_first(&[&["wpctl", "set-mute", SINK, "toggle"], &["pactl", "set-sink-mute", OLD_SINK, "toggle"]])
            }
            SystemAction::VolumeUp => set_volume("6%+", "+6%"),
            SystemAction::VolumeDown => set_volume("6%-", "-6%"),
            SystemAction::SetVolume(percent) => set_volume(&format!("{percent}%"), &format!("{percent}%")),
            SystemAction::Brightness(level) => set_brightness(level),
            SystemAction::ToggleNightLight => toggle_night_light(),
            SystemAction::CaptureScreen => capture(false),
            SystemAction::CaptureArea => capture(true),
            SystemAction::ShowDesktop => show_desktop(),
            SystemAction::ToggleAppearance => toggle_appearance(),
            SystemAction::OpenRecycleBin => run_first(&[&["gio", "open", "trash:///"], &["xdg-open", "trash:///"]]),
            SystemAction::EmptyRecycleBin => run_first(&[&["gio", "trash", "--empty"]]),
        }
    }
}

pub fn is_desktop(name: &str) -> bool {
    std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|desktops| desktops.split(':').any(|desktop| desktop == name))
}

pub fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty())
}

pub fn output_of(program: &str, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new(program).args(arguments).stdin(Stdio::null()).output();
    let output = output.map_err(|error| match error.kind() {
        ErrorKind::NotFound => format!("{program} is not installed"),
        _ => format!("{program}: {error}"),
    })?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(format!("{program}: {}", reason.lines().next().unwrap_or("did not work")))
}

fn run_first(commands: &[&[&str]]) -> Result<(), String> {
    let installed = commands.iter().find(|command| is_installed(command[0]));
    let Some(command) = installed else { return Err(format!("{} is not installed", commands[0][0])) };
    output_of(command[0], &command[1..]).map(|_| ())
}

fn set_volume(new: &str, old: &str) -> Result<(), String> {
    run_first(&[&["wpctl", "set-volume", "-l", "1.0", SINK, new], &["pactl", "set-sink-volume", OLD_SINK, old]])
}

fn log_out() -> Result<(), String> {
    let session = std::env::var("XDG_SESSION_ID").map_err(|_| "The session is unknown")?;
    run_first(&[&["gnome-session-quit", "--logout", "--no-prompt"], &["loginctl", "terminate-session", &session]])
}

fn show_desktop() -> Result<(), String> {
    let desktop = desktop().ok_or("This needs X11")?;
    let is_shown = desktop.numbers(desktop.root, "_NET_SHOWING_DESKTOP").first() == Some(&1);
    let message = [u32::from(!is_shown), 0, 0, 0, 0];
    desktop.send(desktop.root, "_NET_SHOWING_DESKTOP", message).map_err(|error| error.to_string())
}

fn toggle_appearance() -> Result<(), String> {
    let is_dark = output_of("gsettings", &["get", SCHEME[0], SCHEME[1]])?.contains("prefer-dark");
    let new = if is_dark { "default" } else { "prefer-dark" };
    output_of("gsettings", &["set", SCHEME[0], SCHEME[1], new]).map(|_| ())
}
