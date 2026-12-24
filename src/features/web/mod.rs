use gpui_kit::*;

use crate::core::{Action, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Services};
use crate::ui::theme::BLUE;

const NAME: &str = "Web";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page("Search the Web", ("globe", BLUE), "google brave internet", NAME);
    services.commands.borrow_mut().add(command.fallback());
    features.page(WebPage);
    features.handler(Kind::Web, WebHandler);
}

pub fn encode(text: &str) -> String {
    let encoded = text.bytes().map(|byte| match byte {
        byte if byte.is_ascii_alphanumeric() => (byte as char).to_string(),
        byte => format!("%{byte:02X}"),
    });
    encoded.collect()
}

struct WebPage;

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

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let words = query.trim();
        if words.is_empty() { Vec::new() } else { vec![google(words)] }
    }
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
