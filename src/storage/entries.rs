use serde::{Deserialize, Serialize};

use crate::storage::files;

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    #[serde(default)]
    pub keyword: String,
    pub text: String,
}

impl Entry {
    pub fn new(name: &str, keyword: &str, text: &str) -> Self {
        Entry { name: name.to_string(), keyword: keyword.to_string(), text: text.to_string() }
    }
}

pub struct EntryList {
    file: &'static str,
    entries: Vec<Entry>,
}

impl EntryList {
    pub fn load(file: &'static str, examples: Vec<Entry>) -> Self {
        EntryList { file, entries: files::read_json(file).unwrap_or(examples) }
    }

    pub fn all(&self) -> &[Entry] {
        &self.entries
    }

    pub fn get(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }

    pub fn save(&mut self, old_name: Option<&str>, entry: Entry) {
        let old = self.entries.iter_mut().find(|entry| Some(entry.name.as_str()) == old_name);
        match old {
            Some(old) => *old = entry,
            None => self.entries.push(entry),
        }
        files::write_json(self.file, &self.entries);
    }

    pub fn remove(&mut self, name: &str) {
        self.entries.retain(|entry| entry.name != name);
        files::write_json(self.file, &self.entries);
    }
}
