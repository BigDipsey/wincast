use std::path::Path;
use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{
    Action, AnswerSource, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Services, Setting, shared,
};
use crate::features::library::{Book, BookPage, BookSource, create_command, edit_actions};
use crate::features::web::encode;
use crate::storage::{Entry, EntryList};
use crate::ui::theme::BLUE;

const NAME: &str = "Quicklinks";
const PLACES: [&str; 2] = ["{argument}", "{query}"];

pub fn add(features: &mut Features, services: &Services) {
    let book = Rc::new(Book {
        kind: Kind::Quicklink,
        noun: "Quicklink",
        title: NAME,
        placeholder: "Search quicklinks...",
        text_label: "Link",
        example: "https://github.com/search?q={argument}",
        has_many_lines: false,
        icon: |entry| (if wants_argument(entry) { "search" } else { "link" }, BLUE),
        entries: shared(EntryList::load("quicklinks.json", examples())),
    });
    let mut commands = services.commands.borrow_mut();
    commands.add(Command::page("Search Quicklinks", ("link", BLUE), "", NAME).setting(NAME));
    commands.add(create_command(&book, "Create Quicklink", ("link-2", BLUE)));
    services.setting_list.borrow_mut().add(
        Setting::switch("Quicklinks", NAME, ("link", BLUE))
            .main()
            .explain("Open links and folders by a name or keyword")
            .off(),
    );
    services.catalog.borrow_mut().add(BookSource(book.clone()));
    services.catalog.borrow_mut().add_answers(Keywords(book.clone()));
    features.page(BookPage(book.clone()));
    features.handler(Kind::Quicklink, QuicklinkHandler(book));
}

fn examples() -> Vec<Entry> {
    vec![
        Entry::new("Search GitHub", "gh", "https://github.com/search?q={argument}"),
        Entry::new("Search YouTube", "yt", "https://www.youtube.com/results?search_query={argument}"),
        Entry::new("Search Wikipedia", "wiki", "https://de.wikipedia.org/w/index.php?search={argument}"),
        Entry::new("Translate", "tr", "https://translate.google.com/?sl=auto&tl=de&text={argument}"),
    ]
}

fn wants_argument(entry: &Entry) -> bool {
    PLACES.iter().any(|place| entry.text.contains(place))
}

fn link(text: &str, argument: &str) -> String {
    let mut link = text.trim().to_string();
    let is_file = link.contains(":\\") || link.starts_with(['\\', '/', '~']);
    if !link.contains(':') && !is_file {
        link = format!("https://{link}");
    }
    if let (Some(rest), Some(home)) = (link.strip_prefix('~'), std::env::home_dir()) {
        link = format!("{}{rest}", home.display());
    }
    let argument = if is_file { argument.to_string() } else { encode(argument) };
    PLACES.iter().fold(link, |link, place| link.replace(place, &argument))
}

fn filled(entry: &Entry, argument: &str) -> Item {
    let link = link(&entry.text, argument);
    Item {
        section: NAME,
        icon: ("search", BLUE),
        setting: Some(NAME),
        subtitle: link.clone(),
        ..Item::new(Kind::Web, format!("{}: {argument}", entry.name), link)
    }
}

struct Keywords(Rc<Book>);

impl AnswerSource for Keywords {
    fn answers(&self, query: &str) -> Vec<Item> {
        self.find(query).into_iter().collect()
    }
}

impl Keywords {
    fn find(&self, query: &str) -> Option<Item> {
        let (word, argument) = query.trim_start().split_once(' ')?;
        let argument = argument.trim();
        let entries = self.0.entries.borrow();
        let entry =
            entries.all().iter().find(|entry| entry.keyword.eq_ignore_ascii_case(word) && wants_argument(entry))?;
        (!argument.is_empty()).then(|| filled(entry, argument))
    }
}

struct QuicklinkHandler(Rc<Book>);

impl ItemHandler for QuicklinkHandler {
    fn primary(&self) -> &'static str {
        "Open Quicklink"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        match self.0.entry(item) {
            Some(entry) if wants_argument(&entry) => {
                launcher.go_to_page(Rc::new(ArgumentPage(entry)), String::new(), window, cx);
            }
            Some(entry) => launcher.open_target(Path::new(&link(&entry.text, "")), window, cx),
            None => {}
        }
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let copy = Action::copy("Copy Link", item.description.clone());
        [copy].into_iter().chain(edit_actions(&self.0, item)).collect()
    }
}

struct ArgumentPage(Entry);

impl Page for ArgumentPage {
    fn name(&self) -> &'static str {
        "Quicklink"
    }

    fn title(&self) -> String {
        self.0.name.clone()
    }

    fn placeholder(&self) -> &'static str {
        "Type what to search for..."
    }

    fn empty_text(&self, _: &str) -> &'static str {
        "Type something and press Enter"
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let argument = query.trim();
        if argument.is_empty() { Vec::new() } else { vec![filled(&self.0, argument)] }
    }
}

#[cfg(test)]
mod tests {
    use super::link;

    #[test]
    fn fills_links() {
        assert_eq!(link("https://a.b/?q={argument}", "c++ & d"), "https://a.b/?q=c%2B%2B%20%26%20d");
        assert_eq!(link("https://a.b/{query}", "c"), "https://a.b/c");
    }

    #[test]
    fn completes_addresses_but_not_files() {
        assert_eq!(link("github.com", ""), "https://github.com");
        assert_eq!(link("C:\\Users", ""), "C:\\Users");
        assert_eq!(link("/home", ""), "/home");
    }
}
