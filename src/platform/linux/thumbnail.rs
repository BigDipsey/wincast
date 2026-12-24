use std::path::Path;

use super::system::output_of;
use crate::platform::Thumbnail;
use crate::platform::icon_files::cache_file;
use crate::platform::thumbnail::clock;

const SIZE: &str = "800";

pub fn create(path: &Path) -> Thumbnail {
    let ending = path.extension().map(|ending| ending.to_string_lossy().to_lowercase()).unwrap_or_default();
    let png = cache_file(path, "preview");
    let (file, target) = (path.to_string_lossy(), png.to_string_lossy());
    match ending.as_str() {
        "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "m4v" | "mpg" | "mpeg" => {
            if !png.exists() {
                let _ = output_of(
                    "ffmpeg",
                    &["-v", "error", "-y", "-ss", "1", "-i", &file, "-frames:v", "1", "-vf", "scale=800:-2", &target],
                );
            }
            Thumbnail { picture: png.exists().then_some(png), length: length(&file) }
        }
        "mp3" | "flac" | "ogg" | "wav" | "m4a" | "opus" => Thumbnail { picture: None, length: length(&file) },
        "pdf" => {
            if !png.exists() {
                let without_ending = target.trim_end_matches(".png");
                let _ = output_of("pdftoppm", &["-png", "-singlefile", "-scale-to", SIZE, &file, without_ending]);
            }
            Thumbnail { picture: png.exists().then_some(png), length: None }
        }
        _ => Thumbnail::default(),
    }
}

fn length(file: &str) -> Option<String> {
    let seconds =
        output_of("ffprobe", &["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", file]).ok()?;
    Some(clock(seconds.trim().parse::<f64>().ok()? as u64))
}
