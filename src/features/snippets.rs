use std::rc::Rc;

use gpui_kit::{App, Context, Window};

use crate::core::{Action, Command, Features, Item, ItemHandler, Kind, Launcher, Services, Setting, shared};
use crate::features::library::{Book, BookPage, BookSource, create_command, edit_actions};
use crate::storage::{Entry, EntryList};
use crate::ui::theme::YELLOW;

const NAME: &str = "Snippets";
const CLIPBOARD: &str = "{clipboard}";

pub fn add(features: &mut Features, services: &Services) {
    let book = Rc::new(Book {
        kind: Kind::Snippet,
        noun: "Snippet",
        title: NAME,
        placeholder: "Search snippets...",
        text_label: "Snippet",
        example: "Text with {date}, {time} or {clipboard}",
        has_many_lines: true,
        icon: |_| ("braces", YELLOW),
        entries: shared(EntryList::load("snippets.json", vec![Entry::new("Today's Date", "date", "{date}")])),
    });
    let mut commands = services.commands.borrow_mut();
    commands.add(Command::page("Search Snippets", ("braces", YELLOW), "textbausteine", NAME).setting(NAME));
    commands.add(create_command(&book, "Create Snippet", ("square-pen", YELLOW)));
    services
        .setting_list
        .borrow_mut()
        .add(Setting::switch("Snippets", NAME, ("braces", YELLOW)).main().explain("Paste texts you use often").off());
    services.catalog.borrow_mut().add(BookSource(book.clone()));
    features.page(BookPage(book.clone()));
    features.handler(Kind::Snippet, SnippetHandler(book));
}

fn fill(text: &str, cx: &App) -> String {
    let now = chrono::Local::now();
    let text =
        text.replace("{date}", &now.format("%d.%m.%Y").to_string()).replace("{time}", &now.format("%H:%M").to_string());
    if !text.contains(CLIPBOARD) {
        return text;
    }
    let copied = cx.read_from_clipboard().and_then(|item| item.text()).unwrap_or_default();
    text.replace(CLIPBOARD, &copied)
}

struct SnippetHandler(Rc<Book>);

impl ItemHandler for SnippetHandler {
    fn primary(&self) -> &'static str {
        "Paste Snippet"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        launcher.paste(fill(&item.description, cx), window, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let text = item.description.clone();
        let copy = Action::new("Copy to Clipboard", "copy", move |launcher, _, cx| launcher.copy(fill(&text, cx), cx));
        [copy].into_iter().chain(edit_actions(&self.0, item)).collect()
    }
}
