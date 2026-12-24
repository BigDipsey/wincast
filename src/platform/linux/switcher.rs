use std::path::Path;

use super::desktop_entry::DesktopEntry;
use super::x11::desktop;
use crate::platform::AppSwitcher;

pub struct X11Windows;

impl AppSwitcher for X11Windows {
    fn switch_to(&self, shortcut: &Path) -> bool {
        let (Some(desktop), Some(entry)) = (desktop(), DesktopEntry::read(shortcut)) else { return false };
        let names = window_names(shortcut, &entry);
        let windows = desktop.numbers(desktop.root, "_NET_CLIENT_LIST_STACKING");
        let is_wanted = |window: &&u32| desktop.class_names(**window).iter().any(|class| names.contains(class));
        windows.iter().rev().find(is_wanted).is_some_and(|window| desktop.activate(*window).is_ok())
    }
}

fn window_names(shortcut: &Path, entry: &DesktopEntry) -> Vec<String> {
    if !entry.window_class.is_empty() {
        return vec![entry.window_class.to_lowercase()];
    }
    let id = shortcut.file_stem().map(|name| name.to_string_lossy().to_lowercase()).unwrap_or_default();
    let last_part = id.rsplit('.').next().unwrap_or_default().to_string();
    let program = entry.arguments().first().and_then(|program| program.rsplit('/').next().map(str::to_lowercase));
    let program = program.filter(|_| !entry.needs_terminal && entry.arguments().len() == 1);
    [Some(id), Some(last_part), program].into_iter().flatten().filter(|name| !name.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn guesses_window_names() {
        let entry = DesktopEntry { command: "/usr/bin/nautilus %U".to_string(), ..DesktopEntry::default() };
        let names = window_names(Path::new("/apps/org.gnome.Nautilus.desktop"), &entry);
        assert_eq!(names, ["org.gnome.nautilus", "nautilus", "nautilus"]);
    }

    #[test]
    fn ignores_shared_programs() {
        let entry = DesktopEntry { command: "chrome --app=mail".to_string(), ..DesktopEntry::default() };
        assert!(!window_names(Path::new("mail.desktop"), &entry).contains(&"chrome".to_string()));
    }
}
