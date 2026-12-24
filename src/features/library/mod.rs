mod page;

use std::rc::Rc;

use crate::core::{Icon, Item, ItemSource, Kind, Shared};
use crate::storage::{Entry, EntryList};
pub use page::BookPage;

pub struct Book {
    pub kind: Kind,
    pub title: &'static str,
    pub placeholder: &'static str,
    pub icon: fn(&Entry) -> Icon,
    pub entries: Shared<EntryList>,
}

impl Book {
    pub fn item(&self, entry: &Entry) -> Item {
        let id = format!("{:?}:{}", self.kind, entry.name);
        let (icon, setting) = ((self.icon)(entry), Some(self.title));
        Item { icon, setting, description: entry.text.clone(), ..Item::new(self.kind, entry.name.clone(), id) }
    }

    pub fn entry(&self, item: &Item) -> Option<Entry> {
        self.entries.borrow().get(&item.name).cloned()
    }
}

pub struct BookSource(pub Rc<Book>);

impl ItemSource for BookSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item)) {
        self.0.entries.borrow().all().iter().for_each(|entry| visit(&self.0.item(entry)));
    }
}
