mod brave;

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::*;

use crate::core::{
    Action, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Preview, PreviewContent, Services, Shared,
    shared,
};
use crate::ui::theme::{BLUE, ORANGE};
use brave::Brave;

const NAME: &str = "Web";
const PAUSE: Duration = Duration::from_millis(400);

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page("Search the Web", ("globe", BLUE), "google brave internet", NAME);
    services.commands.borrow_mut().add(command.fallback());
    features.page(WebPage { engine: Rc::new(Brave), found: shared(None), searching: shared(None) });
    features.handler(Kind::Web, WebHandler);
}

pub struct WebResult {
    title: String,
    url: String,
    description: String,
}

pub trait SearchEngine {
    fn help(&self) -> &'static str;

    fn start(&self, words: String, cx: &App) -> Task<Result<Vec<WebResult>, String>>;
}

pub fn encode(text: &str) -> String {
    let encoded = text.bytes().map(|byte| match byte {
        byte if byte.is_ascii_alphanumeric() => (byte as char).to_string(),
        byte => format!("%{byte:02X}"),
    });
    encoded.collect()
}

struct Found {
    words: String,
    rows: Vec<Item>,
}

struct WebPage {
    engine: Rc<dyn SearchEngine>,
    found: Shared<Option<Found>>,
    searching: Shared<Option<Task<()>>>,
}

impl WebPage {
    fn search(&self, words: String, cx: &mut Context<Launcher>) -> Task<()> {
        let (engine, found) = (self.engine.clone(), self.found.clone());
        cx.spawn(async move |launcher, cx| {
            cx.background_executor().timer(PAUSE).await;
            let result = cx.update(|cx| engine.start(words.clone(), cx)).await;
            let rows = match result {
                Ok(results) => results.into_iter().map(row).chain([google(&words)]).collect(),
                Err(error) => vec![google(&words), problem(&error, engine.help())],
            };
            *found.borrow_mut() = Some(Found { words, rows });
            let _ = launcher.update(cx, |launcher, cx| launcher.refresh_page(NAME, cx));
        })
    }
}

impl Page for WebPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefix(&self) -> Option<&'static str> {
        Some("s ")
    }

    fn placeholder(&self) -> &'static str {
        "Search the web..."
    }

    fn empty_text(&self, _: &str) -> &'static str {
        "Type to search the web"
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        let words = query.trim();
        if words.is_empty() {
            self.leave(cx);
            return Vec::new();
        }
        if let Some(found) = self.found.borrow().as_ref().filter(|found| found.words == words) {
            return found.rows.clone();
        }
        *self.searching.borrow_mut() = Some(self.search(words.to_string(), cx));
        vec![google(words)]
    }

    fn preview(&self, item: &Item, _: &mut Context<Launcher>) -> Option<Preview> {
        let facts = vec![("Title", item.name.clone()), ("Link", item.id())];
        (!item.description.is_empty())
            .then(|| Preview { content: PreviewContent::Text(item.description.clone()), facts })
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        *self.searching.borrow_mut() = None;
        *self.found.borrow_mut() = None;
    }
}

fn row(result: WebResult) -> Item {
    Item {
        subtitle: result.url.clone(),
        description: result.description,
        ..Item::new(Kind::Web, result.title, result.url)
    }
}

fn problem(error: &str, help: &str) -> Item {
    let icon = ("triangle-alert", ORANGE);
    Item { subtitle: help.to_string(), icon, ..Item::new(Kind::Web, format!("No web results: {error}"), help) }
}

fn google(words: &str) -> Item {
    let url = format!("https://www.google.com/search?q={}", encode(words));
    Item { subtitle: url.clone(), ..Item::new(Kind::Web, format!("Search Google for: {words}"), url) }
}

struct WebHandler;

impl ItemHandler for WebHandler {
    fn primary(&self) -> &'static str {
        "Open in Browser"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        launcher.open_target(&item.path, window, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        vec![Action::copy("Copy Link", item.id())]
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn makes_text_safe_for_links() {
        assert_eq!(super::encode("c++ & d"), "c%2B%2B%20%26%20d");
    }
}
