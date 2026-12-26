use std::path::{Path, PathBuf};

const MOST_FILES: usize = 60_000;
const DEEPEST: usize = 5;
const SKIPPED: [&str; 2] = ["node_modules", "target"];

pub fn walk(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    visit_files(folder, &mut |folder, name| files.push((name.to_string(), folder.join(name))));
    files
}

pub fn visit_files(folder: &Path, visit: &mut dyn FnMut(&Path, &str)) {
    let mut left = MOST_FILES;
    visit_folder(folder, 0, &mut left, visit);
}

fn visit_folder(folder: &Path, depth: usize, left: &mut usize, visit: &mut dyn FnMut(&Path, &str)) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut folders = Vec::new();
    for entry in entries.flatten() {
        let (Ok(name), Ok(kind)) = (entry.file_name().into_string(), entry.file_type()) else { continue };
        if name.starts_with('.') || SKIPPED.contains(&name.as_str()) {
            continue;
        }
        if kind.is_dir() {
            folders.push(entry.path());
        } else if *left > 0 {
            *left -= 1;
            visit(folder, &name);
        }
    }
    for folder in folders.iter().filter(|_| depth < DEEPEST) {
        if *left > 0 {
            visit_folder(folder, depth + 1, left, visit);
        }
    }
}
