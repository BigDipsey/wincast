mod form;
mod page;

use std::rc::Rc;

use crate::core::{Action, Command, Icon, Item, ItemSource, Kind, Question, Shared};
use crate::storage::{Entry, EntryList};
use form::Form;
pub use page::BookPage;

pub struct Book {
    pub kind: Kind,
    pub noun: &'static str,
    pub title: &'static str,
    pub placeholder: &'static str,
    pub text_label: &'static str,
    pub example: &'static str,
    pub has_many_lines: bool,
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

pub fn create_command(book: &Rc<Book>, name: &str, icon: Icon) -> Command {
    let (book, setting) = (book.clone(), book.title);
    let command = Command::new(name, icon, "new neu", move |_, launcher, window, cx| {
        let form = Form::new(book.clone(), None, window, cx);
        launcher.show_screen(Rc::new(form), window, cx);
    });
    command.setting(setting)
}

pub fn edit_actions(book: &Rc<Book>, item: &Item) -> [Action; 2] {
    let (edited, deleted) = ((book.clone(), item.clone()), (book.clone(), item.clone()));
    let edit = Action::new("Edit", "pencil", move |launcher, window, cx| {
        let (book, item) = &edited;
        let form = Form::new(book.clone(), book.entry(item), window, cx);
        launcher.show_screen(Rc::new(form), window, cx);
    });
    let delete = Action::new("Delete", "trash", move |launcher, _, cx| {
        let (book, item) = deleted.clone();
        launcher.ask(delete_question(book, item), cx);
    });
    [edit, delete.destructive()]
}

fn delete_question(book: Rc<Book>, item: Item) -> Question {
    let name = item.name.clone();
    Question {
        title: format!("Delete \"{name}\"?"),
        message: "This can't be undone.".to_string(),
        button: "Delete",
        item,
        confirm: Rc::new(move |launcher, _, cx| {
            book.entries.borrow_mut().remove(&name);
            launcher.refresh(cx);
        }),
    }
}
