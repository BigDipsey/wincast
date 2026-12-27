mod brave;
mod duckduckgo;

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::*;

use crate::core::{
    Action, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Preview, PreviewContent, Services, Setting,
    Shared, shared,
};
use crate::storage::Settings;
use crate::ui::theme::{BLUE, ORANGE};
use brave::Brave;
use duckduckgo::DuckDuckGo;

const NAME: &str = "Web";
const SUGGESTIONS: &str = "Web suggestions";
const SUGGESTIONS_HELP: &str = "Sends what you type in the web search to DuckDuckGo while you type.";
const MOST_SUGGESTIONS: usize = 5;
const SHORT_PAUSE: Duration = Duration::from_millis(120);
const LONG_PAUSE: Duration = Duration::from_millis(280);

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page("Search the Web", ("globe", BLUE), "google brave internet", NAME);
    services.commands.borrow_mut().add(command.fallback());
    services
        .setting_list
        .borrow_mut()
        .add(Setting::switch("Launcher", SUGGESTIONS, ("globe", BLUE)).explain(SUGGESTIONS_HELP));
    features.page(WebPage {
        engine: Rc::new(Brave),
        suggestions: Rc::new(DuckDuckGo),
        settings: services.settings.clone(),
        found: shared(None),
        searching: shared(None),
    });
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

pub trait SuggestionSource {
    fn start(&self, words: String, cx: &App) -> Task<Vec<String>>;
}

pub fn encode(text: &str) -> String {
    let encoded = text.bytes().map(|byte| match byte {
        byte if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) => (byte as char).to_string(),
        byte => format!("%{byte:02X}"),
    });
    encoded.collect()
}

#[derive(Default)]
struct Found {
    words: String,
    suggestions: Vec<Item>,
    results: Vec<Item>,
    problem: Option<Item>,
}

impl Found {
    fn rows(&self) -> Vec<Item> {
        let found = self.results.iter().chain(&self.suggestions).chain(&self.problem);
        [google(&self.words)].into_iter().chain(found.cloned()).collect()
    }
}

struct WebPage {
    engine: Rc<dyn SearchEngine>,
    suggestions: Rc<dyn SuggestionSource>,
    settings: Shared<Settings>,
    found: Shared<Option<Found>>,
    searching: Shared<Option<Task<()>>>,
}

impl WebPage {
    fn search(&self, words: String, cx: &mut Context<Launcher>) -> Task<()> {
        let (engine, source, found) = (self.engine.clone(), self.suggestions.clone(), self.found.clone());
        let has_suggestions = self.settings.borrow().is_on(SUGGESTIONS);
        cx.spawn(async move |launcher, cx| {
            cx.background_executor().timer(SHORT_PAUSE).await;
            if has_suggestions {
                let suggestions = cx.update(|cx| source.start(words.clone(), cx)).await;
                let suggestions = suggestion_rows(&words, suggestions);
                *found.borrow_mut() = Some(Found { words: words.clone(), suggestions, ..Found::default() });
                show_news(&launcher, cx);
            }
            cx.background_executor().timer(LONG_PAUSE).await;
            let result = cx.update(|cx| engine.start(words.clone(), cx)).await;
            let mut news = found.borrow_mut().take().unwrap_or_default();
            news.words = words;
            match result {
                Ok(results) => news.results = results.into_iter().map(row).collect(),
                Err(error) => news.problem = Some(problem(&error, engine.help())),
            }
            *found.borrow_mut() = Some(news);
            show_news(&launcher, cx);
        })
    }
}

fn show_news(launcher: &WeakEntity<Launcher>, cx: &mut AsyncApp) {
    let _ = launcher.update(cx, |launcher, cx| {
        if launcher.page.name() == NAME {
            let selected = launcher.current().map(|item| item.path.clone());
            launcher.refresh_and_select(|row| Some(&row.path) == selected.as_ref(), cx);
        }
    });
}

impl Page for WebPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &["s "]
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
            return found.rows();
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
    Item::new(Kind::Web, format!("Search Google for: {words}"), google_address(words))
}

fn google_address(words: &str) -> String {
    format!("https://www.google.com/search?q={}", encode(words))
}

fn suggestion_rows(words: &str, suggestions: Vec<String>) -> Vec<Item> {
    let new = suggestions.into_iter().filter(|suggestion| !suggestion.eq_ignore_ascii_case(words));
    new.take(MOST_SUGGESTIONS).map(|suggestion| suggestion_row(&suggestion)).collect()
}

fn suggestion_row(suggestion: &str) -> Item {
    let icon = ("search", BLUE);
    Item { section: "Suggestions", icon, ..Item::new(Kind::Web, suggestion, google_address(suggestion)) }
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
    use super::{Found, google, google_address, problem, suggestion_rows};

    #[test]
    fn puts_results_before_suggestions() {
        let suggestions = suggestion_rows("Owl", vec!["owl".into(), "owl carousel".into()]);
        let (results, problem) = (vec![google("result")], Some(problem("no key", "https://a.b")));
        let found = Found { words: "Owl".into(), suggestions, results, problem };
        let names: Vec<String> = found.rows().into_iter().map(|row| row.name).collect();
        assert_eq!(
            names,
            ["Search Google for: Owl", "Search Google for: result", "owl carousel", "No web results: no key"]
        );
        assert_eq!(found.rows()[2].id(), google_address("owl carousel"));
    }

    #[test]
    fn makes_text_safe_for_links() {
        assert_eq!(super::encode("c++ & d-e"), "c%2B%2B%20%26%20d-e");
    }
}
