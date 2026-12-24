use std::collections::HashSet;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::desktop_entry::DesktopEntry;
use super::system::output_of;
use crate::platform::walk::walk;

const EXECUTABLE: u32 = 0o111;
const DISPLAY: [&str; 4] = ["DISPLAY", "XAUTHORITY", "WAYLAND_DISPLAY", "XDG_RUNTIME_DIR"];
const TERMINALS: [(&str, &str); 7] = [
    ("xdg-terminal-exec", ""),
    ("gnome-terminal", "--"),
    ("konsole", "-e"),
    ("kitty", ""),
    ("alacritty", "-e"),
    ("foot", ""),
    ("xterm", "-e"),
];

pub fn data_folders() -> Vec<PathBuf> {
    let own = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let own = own.or_else(|| Some(std::env::home_dir()?.join(".local/share")));
    let shared = std::env::var("XDG_DATA_DIRS").ok().filter(|folders| !folders.is_empty());
    let shared = shared.unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    let extra = ["/var/lib/flatpak/exports/share", "/var/lib/snapd/desktop"];
    let flatpak = own.iter().map(|folder| folder.join("flatpak/exports/share")).collect::<Vec<_>>();
    let all = own.into_iter().chain(flatpak).chain(shared.split(':').chain(extra).map(PathBuf::from));
    let mut seen = HashSet::new();
    all.filter(|folder| seen.insert(folder.clone())).collect()
}

pub fn installed_apps() -> Vec<(String, PathBuf)> {
    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    for folder in data_folders().into_iter().map(|folder| folder.join("applications")) {
        for (file, path) in walk(&folder) {
            if !file.ends_with(".desktop") || !seen.insert(file) {
                continue;
            }
            if let Some(entry) = DesktopEntry::read(&path).filter(DesktopEntry::is_visible) {
                apps.push((entry.name, path));
            }
        }
    }
    apps
}

pub fn start_app(path: &Path) -> Result<(), String> {
    let (arguments, folder) = command_of(path)?;
    let (program, arguments) = arguments.split_first().ok_or("The app has no command")?;
    start_program(program, arguments, &folder)
}

pub fn start_as_admin(path: &Path) -> Result<(), String> {
    if !is_installed("pkexec") {
        return Err("pkexec is not installed".to_string());
    }
    let (command, folder) = match path.extension().is_some_and(|ending| ending == "desktop") {
        true => command_of(path)?,
        false if is_program(path) => (vec![path.display().to_string()], String::new()),
        false => command_for_file(path)?,
    };
    let display = DISPLAY.iter().filter_map(|name| Some(format!("{name}={}", std::env::var(name).ok()?)));
    let arguments: Vec<String> = std::iter::once("env".to_string()).chain(display).chain(command).collect();
    start_program("pkexec", &arguments, &folder)
}

fn is_program(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|data| data.is_file() && data.permissions().mode() & EXECUTABLE != 0)
}

fn command_for_file(path: &Path) -> Result<(Vec<String>, String), String> {
    let file = path.display().to_string();
    let kind = output_of("xdg-mime", &["query", "filetype", &file])?;
    let app = output_of("xdg-mime", &["query", "default", kind.trim()])?;
    let entries = data_folders().into_iter().map(|folder| folder.join("applications").join(app.trim()));
    let entry = entries.into_iter().find(|entry| entry.is_file()).ok_or("No program found that opens this file")?;
    let (mut command, folder) = command_of(&entry)?;
    command.push(file);
    Ok((command, folder))
}

fn command_of(path: &Path) -> Result<(Vec<String>, String), String> {
    let entry = DesktopEntry::read(path).ok_or("The app is not installed anymore")?;
    let mut arguments = entry.arguments();
    if entry.needs_terminal {
        let (terminal, option) = TERMINALS.iter().find(|(name, _)| is_installed(name)).ok_or("No terminal found")?;
        let prefix = [terminal, option].into_iter().filter(|word| !word.is_empty()).map(|word| word.to_string());
        arguments.splice(0..0, prefix.collect::<Vec<_>>());
    }
    Ok((arguments, entry.folder))
}

pub fn start_program(program: &str, arguments: &[String], folder: &str) -> Result<(), String> {
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).process_group(0);
    if !folder.is_empty() {
        command.current_dir(folder);
    }
    let mut app = command.spawn().map_err(|error| format!("Could not start {program}: {error}"))?;
    std::thread::spawn(move || app.wait());
    Ok(())
}

pub fn is_installed(program: &str) -> bool {
    let folders = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&folders).any(|folder| folder.join(program).is_file())
}
