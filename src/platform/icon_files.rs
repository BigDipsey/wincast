use std::path::{Path, PathBuf};

pub type IconFile = (PathBuf, Option<PathBuf>);

pub fn load_icons(paths: Vec<PathBuf>) -> Vec<IconFile> {
    paths
        .into_iter()
        .map(|path| {
            let icon = find_icon(&path);
            (path, icon)
        })
        .collect()
}

pub fn cache_file(path: &Path, kind: &str) -> PathBuf {
    let changed = std::fs::metadata(path).and_then(|data| data.modified()).ok();
    let changed = changed.and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok()).map(|time| time.as_secs());
    cache_folder().join(format!("{kind}-{}-{}.png", hash(path), changed.unwrap_or(0)))
}

fn cache_folder() -> PathBuf {
    let folder = std::env::temp_dir().join("wincast-icons");
    let _ = std::fs::create_dir_all(&folder);
    folder
}

fn hash(path: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut hasher);
    hasher.finish()
}

#[cfg(windows)]
fn find_icon(path: &Path) -> Option<PathBuf> {
    let png = cache_folder().join(format!("{}.png", hash(path)));
    if !png.exists() {
        let icon = file_icon_provider::get_file_icon(path, 64).ok()?;
        image::save_buffer(&png, &icon.pixels, icon.width, icon.height, image::ExtendedColorType::Rgba8).ok()?;
    }
    Some(png)
}

#[cfg(not(windows))]
use crate::platform::linux::icon_theme::find_icon;
