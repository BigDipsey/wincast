use std::path::{Path, PathBuf};

const MOST_FILES: usize = 60_000;
const DEEPEST: usize = 5;
const SKIPPED: [&str; 2] = ["node_modules", "target"];

pub fn walk(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    add_files(folder, 0, &mut files);
    files
}

fn add_files(folder: &Path, depth: usize, files: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        if files.len() >= MOST_FILES {
            return;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(kind) = entry.file_type() else { continue };
        if name.starts_with('.') || SKIPPED.contains(&name.as_str()) {
            continue;
        }
        if !kind.is_dir() {
            files.push((name, entry.path()));
        } else if depth < DEEPEST {
            add_files(&entry.path(), depth + 1, files);
        }
    }
}
