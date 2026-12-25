use std::collections::BTreeMap;

use crate::core::Item;
use crate::storage::files;

const FILE: &str = "settings.json";
const OWN_FILES: [&str; 4] = [FILE, "theme.json", "usage.json", "hotkeys.json"];

#[derive(Default)]
pub struct Settings(BTreeMap<String, String>);

impl Settings {
    pub fn is_first_start() -> bool {
        OWN_FILES.iter().all(|file| !files::folder().join(file).exists())
    }

    pub fn load() -> Self {
        Settings(files::read_json(FILE).unwrap_or_default())
    }

    pub fn get<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.0.get(name).map(String::as_str).unwrap_or(default)
    }

    pub fn is_on(&self, name: &str) -> bool {
        self.get(name, "On") == "On"
    }

    pub fn allows(&self, item: &Item) -> bool {
        item.setting.is_none_or(|setting| self.is_on(setting))
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.0.insert(name.to_string(), value.to_string());
        files::write_json(FILE, &self.0);
    }
}
