use crate::storage::files;

const FILE: &str = "desktop-key.txt";

pub fn load_desktop_key() -> Option<String> {
    files::read(FILE)
}

pub fn save_desktop_key(value: &str) {
    files::write(FILE, value);
}

pub fn forget_desktop_key() {
    files::remove(FILE);
}
