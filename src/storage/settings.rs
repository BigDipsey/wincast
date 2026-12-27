use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::core::Item;
use crate::storage::files;

const FILE: &str = "settings.json";
const HIDDEN: &str = "Hidden";
const OWN_FILES: [&str; 4] = [FILE, "theme.json", "usage.json", "hotkeys.json"];

#[derive(Default)]
pub struct Settings {
    values: BTreeMap<String, String>,
    hidden: BTreeSet<PathBuf>,
    off_at_first: BTreeSet<&'static str>,
}

impl Settings {
    pub fn is_first_start() -> bool {
        OWN_FILES.iter().all(|file| !files::folder().join(file).exists())
    }

    pub fn load() -> Self {
        let values: BTreeMap<String, String> = files::read_json(FILE).unwrap_or_default();
        let hidden = values.get(HIDDEN).into_iter().flat_map(|paths| paths.lines()).map(PathBuf::from).collect();
        Settings { values, hidden, off_at_first: BTreeSet::new() }
    }

    pub fn get<'a>(&'a self, name: &str, default: &'a str) -> &'a str {
        self.values.get(name).map(String::as_str).unwrap_or(default)
    }

    pub fn is_on(&self, name: &str) -> bool {
        self.get(name, if self.off_at_first.contains(name) { "Off" } else { "On" }) == "On"
    }

    pub fn turn_off_at_first(&mut self, name: &'static str) {
        self.off_at_first.insert(name);
    }

    pub fn allows(&self, item: &Item) -> bool {
        item.setting.is_none_or(|setting| self.is_on(setting)) && !self.hidden.contains(&item.path)
    }

    pub fn hidden(&self) -> impl Iterator<Item = &Path> {
        self.hidden.iter().map(PathBuf::as_path)
    }

    pub fn hide(&mut self, path: &Path) {
        self.hidden.insert(path.to_path_buf());
        self.save_hidden();
    }

    pub fn show_again(&mut self, path: &Path) {
        self.hidden.remove(path);
        self.save_hidden();
    }

    fn save_hidden(&mut self) {
        let paths: Vec<String> = self.hidden.iter().map(|path| path.display().to_string()).collect();
        self.set(HIDDEN, &paths.join("\n"));
    }

    pub fn set(&mut self, name: &str, value: &str) {
        self.values.insert(name.to_string(), value.to_string());
        files::write_json(FILE, &self.values);
    }
}
