use std::path::PathBuf;

pub fn home_folder() -> PathBuf {
    std::env::home_dir().unwrap_or_else(std::env::temp_dir)
}

#[cfg(windows)]
pub fn config_folder() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

#[cfg(windows)]
pub fn user_folder(name: &str) -> Option<PathBuf> {
    Some(std::env::home_dir()?.join(name))
}

#[cfg(not(windows))]
pub fn config_folder() -> Option<PathBuf> {
    let chosen = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|folder| folder.is_absolute());
    chosen.or_else(|| Some(std::env::home_dir()?.join(".config")))
}

#[cfg(not(windows))]
pub fn user_folder(name: &str) -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    let list = std::fs::read_to_string(config_folder()?.join("user-dirs.dirs")).unwrap_or_default();
    Some(chosen_folder(&list, name, &home).unwrap_or_else(|| home.join(name)))
}

#[cfg(not(windows))]
fn chosen_folder(list: &str, name: &str, home: &std::path::Path) -> Option<PathBuf> {
    let key = match name {
        "Downloads" => "XDG_DOWNLOAD_DIR=".to_string(),
        _ => format!("XDG_{}_DIR=", name.to_uppercase()),
    };
    let value = list.lines().find_map(|line| line.trim().strip_prefix(&key))?.trim_matches('"');
    match value.strip_prefix("$HOME") {
        Some(rest) => Some(home.join(rest.trim_start_matches('/'))),
        None => Some(PathBuf::from(value)),
    }
}

#[cfg(all(test, not(windows)))]
mod tests {
    use std::path::{Path, PathBuf};

    use super::chosen_folder;

    #[test]
    fn reads_translated_folders() {
        let list = "# comment\nXDG_DESKTOP_DIR=\"$HOME/Schreibtisch\"\nXDG_DOWNLOAD_DIR=\"/data/down\"\n";
        let find = |name| chosen_folder(list, name, Path::new("/home/me"));
        assert_eq!(find("Desktop"), Some(PathBuf::from("/home/me/Schreibtisch")));
        assert_eq!(find("Downloads"), Some(PathBuf::from("/data/down")));
        assert_eq!(find("Pictures"), None);
    }
}
