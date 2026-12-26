use crate::storage::files;

const FILE: &str = "version.txt";

pub fn load_version() -> Option<String> {
    files::read(FILE).map(|version| version.trim().to_string())
}

pub fn save_version(version: &str) {
    files::write(FILE, version);
}
