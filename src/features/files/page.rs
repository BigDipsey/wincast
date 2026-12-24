use gpui_kit::*;

use super::Files;
use crate::core::{Item, Launcher, Page, Ranking, Shared};
use crate::storage::Usage;

pub const NAME: &str = "Files";

pub struct FilesPage {
    files: Files,
    usage: Shared<Usage>,
}

impl FilesPage {
    pub fn new(files: Files, usage: Shared<Usage>) -> Self {
        FilesPage { files, usage }
    }
}

impl Page for FilesPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefix(&self) -> Option<&'static str> {
        Some("f ")
    }

    fn placeholder(&self) -> &'static str {
        "Search files..."
    }

    fn empty_text(&self, query: &str) -> &'static str {
        if query.is_empty() { "Type to search your files" } else { "No results" }
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let usage = self.usage.borrow();
        let mut ranking = Ranking::new(query, &usage);
        self.files.borrow().iter().for_each(|file| ranking.offer(file, 0));
        ranking.finish()
    }
}
