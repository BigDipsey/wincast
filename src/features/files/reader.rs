use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::core::{Item, Preview, PreviewContent};
use crate::platform::{Thumbnail, is_online_only};

const TEXT_BYTES: u64 = 3000;
const MOVING_PICTURES: [&str; 2] = ["gif", "svg"];
const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "webp", "bmp"];
const BIGGEST_PICTURE: u64 = 15_000_000;
const VIDEOS: [&str; 9] = ["mp4", "mkv", "mov", "avi", "webm", "wmv", "m4v", "mpg", "mpeg"];

pub enum Content {
    Text(String),
    Picture(PathBuf),
    Loading,
    Nothing,
}

pub struct FileInfo {
    pub path: PathBuf,
    pub content: Content,
    size: String,
    changed: String,
    length: Option<String>,
}

impl FileInfo {
    pub fn read(path: &Path) -> Self {
        let data = std::fs::metadata(path).ok();
        let changed = data.as_ref().and_then(|data| data.modified().ok());
        let changed =
            changed.map(|time| chrono::DateTime::<chrono::Local>::from(time).format("%d.%m.%Y %H:%M").to_string());
        let content = if data.as_ref().is_none_or(is_online_only) { Content::Nothing } else { read_content(path) };
        FileInfo {
            path: path.to_path_buf(),
            content,
            size: data.map(|data| size(data.len())).unwrap_or_default(),
            changed: changed.unwrap_or_default(),
            length: None,
        }
    }

    pub fn finish(&mut self, thumbnail: Thumbnail) {
        self.length = thumbnail.length;
        self.content = match thumbnail.picture {
            Some(picture) => Content::Picture(picture),
            None => picture(&self.path),
        };
    }

    pub fn preview(&self, item: &Item) -> Preview {
        let content = match &self.content {
            Content::Text(text) => PreviewContent::Text(text.clone()),
            Content::Picture(path) => {
                PreviewContent::Picture { path: path.clone(), is_video: is_one_of(&self.path, &VIDEOS) }
            }
            Content::Loading => PreviewContent::Loading,
            Content::Nothing => PreviewContent::Nothing(item.icon),
        };
        let facts = vec![
            ("Name", item.name.clone()),
            ("Path", item.subtitle.clone()),
            ("Size", self.size.clone()),
            ("Changed", self.changed.clone()),
        ];
        let facts = facts.into_iter().chain(self.length.clone().map(|length| ("Length", length))).collect();
        Preview { content, facts }
    }
}

fn read_content(path: &Path) -> Content {
    if is_one_of(path, &MOVING_PICTURES) {
        return Content::Picture(path.to_path_buf());
    }
    read_text(path).map_or(Content::Loading, Content::Text)
}

fn picture(path: &Path) -> Content {
    let is_small = std::fs::metadata(path).is_ok_and(|data| data.len() < BIGGEST_PICTURE);
    if is_small && is_one_of(path, &PICTURES) { Content::Picture(path.to_path_buf()) } else { Content::Nothing }
}

fn is_one_of(path: &Path, endings: &[&str]) -> bool {
    let ending = path.extension().and_then(|ending| ending.to_str()).unwrap_or("").to_lowercase();
    endings.contains(&ending.as_str())
}

fn read_text(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    File::open(path).ok()?.take(TEXT_BYTES).read_to_end(&mut bytes).ok()?;
    let is_text = !bytes.contains(&0) && !bytes.starts_with(b"%PDF");
    is_text.then(|| String::from_utf8_lossy(&bytes).into_owned())
}

fn size(bytes: u64) -> String {
    match bytes {
        0..1_000 => format!("{bytes} B"),
        1_000..1_000_000 => format!("{} KB", bytes / 1_000),
        1_000_000..1_000_000_000 => format!("{:.1} MB", bytes as f64 / 1e6),
        _ => format!("{:.1} GB", bytes as f64 / 1e9),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_sizes() {
        assert_eq!(size(999), "999 B");
        assert_eq!(size(20_500), "20 KB");
        assert_eq!(size(1_550_000_000), "1.6 GB");
    }

    #[test]
    fn knows_file_types() {
        assert!(is_one_of(Path::new("a/Photo.JPG"), &PICTURES));
        assert!(!is_one_of(Path::new("a/jpg"), &PICTURES));
    }
}
