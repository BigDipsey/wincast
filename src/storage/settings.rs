use std::collections::BTreeMap;

use crate::storage::files;

const FILE: &str = "settings.json";

#[derive(Default)]
pub struct Settings(BTreeMap<String, String>);

impl Settings {
    pub fn load() -> Self {
        Settings(files::read_json(FILE).unwrap_or_default())
    }

    pub fn get<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.0.get(name).map(String::as_str).unwrap_or(default)
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.0.insert(name.to_string(), value.to_string());
        files::write_json(FILE, &self.0);
    }
}
