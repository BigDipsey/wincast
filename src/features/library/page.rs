use std::rc::Rc;

use gpui_kit::Context;

use super::Book;
use crate::core::{Item, Launcher, Page, Preview, PreviewContent};

pub struct BookPage(pub Rc<Book>);

impl Page for BookPage {
    fn name(&self) -> &'static str {
        self.0.title
    }

    fn placeholder(&self) -> &'static str {
        self.0.placeholder
    }

    fn empty_text(&self, query: &str) -> &'static str {
        if query.is_empty() { "Nothing here yet" } else { "No results" }
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let query = query.trim().to_lowercase();
        let mut rows: Vec<Item> = self.0.entries.borrow().all().iter().map(|entry| self.0.item(entry)).collect();
        rows.retain(|row| row.key.contains(&query) || row.description.to_lowercase().contains(&query));
        rows
    }

    fn preview(&self, item: &Item, _: &mut Context<Launcher>) -> Option<Preview> {
        let keyword = self.0.entry(item).map(|entry| entry.keyword).filter(|keyword| !keyword.is_empty());
        let facts = vec![("Name", item.name.clone()), ("Keyword", keyword.unwrap_or("None".to_string()))];
        Some(Preview { content: PreviewContent::of_text(&item.description), facts })
    }
}
