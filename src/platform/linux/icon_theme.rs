use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use super::apps::data_folders;
use super::desktop_entry::DesktopEntry;
use super::system::output_of;
use crate::platform::config_folder;

const SIZES: [&str; 8] = ["64", "48", "128", "256", "scalable", "96", "512", "32"];
const FALLBACK_THEMES: [&str; 4] = ["hicolor", "Adwaita", "breeze", "Papirus"];
const FILE_ICONS: [(&str, &[&str]); 6] = [
    ("image-x-generic", &["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "heic", "avif"]),
    ("video-x-generic", &["mp4", "mkv", "mov", "avi", "webm", "wmv", "m4v", "mpg", "mpeg"]),
    ("audio-x-generic", &["mp3", "flac", "ogg", "wav", "m4a", "opus"]),
    ("package-x-generic", &["zip", "tar", "gz", "xz", "zst", "7z", "rar", "deb", "rpm"]),
    ("x-office-document", &["pdf", "odt", "doc", "docx"]),
    ("x-office-spreadsheet", &["ods", "xls", "xlsx", "csv"]),
];

pub fn find_icon(path: &Path) -> Option<PathBuf> {
    let ending = path.extension().and_then(|ending| ending.to_str()).unwrap_or_default().to_lowercase();
    if ending == "desktop" {
        return find(&DesktopEntry::read(path)?.icon, "apps");
    }
    let known = FILE_ICONS.iter().find(|(_, endings)| endings.contains(&ending.as_str()));
    find(known.map_or("text-x-generic", |(name, _)| name), "mimetypes")
}

fn find(name: &str, context: &str) -> Option<PathBuf> {
    if name.starts_with('/') {
        return Some(PathBuf::from(name)).filter(|path| path.is_file());
    }
    let name = [".png", ".svg", ".xpm"].iter().find_map(|ending| name.strip_suffix(ending)).unwrap_or(name);
    if name.is_empty() {
        return None;
    }
    let themed = theme_folders().iter().find_map(|theme| find_in_theme(theme, name, context));
    themed.or_else(|| data_folders().iter().find_map(|folder| with_ending(&folder.join("pixmaps").join(name))))
}

fn find_in_theme(theme: &Path, name: &str, context: &str) -> Option<PathBuf> {
    SIZES.iter().find_map(|size| {
        let square = if *size == "scalable" { size.to_string() } else { format!("{size}x{size}") };
        let layouts = [theme.join(square).join(context), theme.join(context).join(size)];
        layouts.iter().find_map(|folder| with_ending(&folder.join(name)))
    })
}

fn with_ending(path: &Path) -> Option<PathBuf> {
    ["png", "svg"]
        .iter()
        .map(|ending| PathBuf::from(format!("{}.{ending}", path.display())))
        .find(|path| path.is_file())
}

fn theme_folders() -> &'static [PathBuf] {
    static FOLDERS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    FOLDERS.get_or_init(|| {
        let themes: Vec<String> = chosen_theme().into_iter().chain(FALLBACK_THEMES.map(str::to_string)).collect();
        let own = std::env::home_dir().map(|home| home.join(".icons"));
        let bases: Vec<PathBuf> =
            own.into_iter().chain(data_folders().iter().map(|folder| folder.join("icons"))).collect();
        let all = themes.iter().flat_map(|theme| bases.iter().map(move |base| base.join(theme)));
        all.filter(|folder| folder.is_dir()).collect()
    })
}

fn chosen_theme() -> Option<String> {
    let kde = config_folder().and_then(|folder| std::fs::read_to_string(folder.join("kdeglobals")).ok());
    let kde = kde.and_then(|text| {
        let icons =
            text.lines().skip_while(|line| *line != "[Icons]").skip(1).take_while(|line| !line.starts_with('['));
        icons.into_iter().find_map(|line| line.strip_prefix("Theme=").map(str::to_string))
    });
    kde.or_else(|| {
        let theme = output_of("gsettings", &["get", "org.gnome.desktop.interface", "icon-theme"]).ok()?;
        Some(theme.trim().trim_matches('\'').to_string())
    })
}
