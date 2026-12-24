use std::collections::BTreeMap;
use std::path::Path;

use crate::storage::files;

const FILE: &str = "usage.json";

#[derive(Default)]
pub struct Usage(BTreeMap<String, u32>);

impl Usage {
    pub fn load() -> Self {
        Usage(files::read_json(FILE).unwrap_or_default())
    }

    pub fn count(&self, path: &Path) -> u32 {
        self.0.get(path.to_string_lossy().as_ref()).copied().unwrap_or(0)
    }

    pub fn add(&mut self, path: &Path) {
        *self.0.entry(path.to_string_lossy().into_owned()).or_insert(0) += 1;
        files::write_json(FILE, &self.0);
    }

    pub fn clear(&mut self) {
        self.0.clear();
        files::remove(FILE);
    }
}
