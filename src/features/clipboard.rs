use std::time::Duration;

use gpui_kit::*;

use crate::core::{
    Action, Command, Features, Item, ItemHandler, Kind, Launcher, Page, Preview, PreviewContent, Services, Setting,
    Shared, hex_color, shared,
};
use crate::platform::clipboard_version;
use crate::ui::theme::RED;

const NAME: &str = "Clipboard";
const SETTING: &str = "Clipboard history";
const SECTION: &str = "Clipboard";
const MOST_ENTRIES: usize = 50;
const LONGEST_ENTRY: usize = 20_000;
const PAUSE: Duration = Duration::from_millis(600);

pub fn add(features: &mut Features, services: &Services) {
    let history = shared(History::default());
    let command = Command::page("Clipboard History", ("clipboard-list", RED), "zwischenablage", NAME);
    services.commands.borrow_mut().add(command.setting(SETTING).suggested());
    features.page(ClipboardPage(history.clone()));
    features.handler(Kind::Clip, ClipHandler(history.clone()));

    let mut settings = services.setting_list.borrow_mut();
    let changed = history.clone();
    settings.add(
        Setting::switch("Clipboard", SETTING, ("clipboard-list", RED))
            .main()
            .explain("Keeps what you copied until you quit WinCast")
            .on_change(move |new, _, _| {
                if new == "Off" {
                    changed.borrow_mut().clear();
                }
                Ok(())
            }),
    );
    let cleared = history.clone();
    settings.add(Setting::action(SECTION, "Clear clipboard history", ("trash", RED), move |_, cx| {
        cleared.borrow_mut().clear();
        cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
        Ok(Some("Clipboard history cleared".to_string()))
    }));
    features.on_start(move |_, cx| watch(history, cx));
}

#[derive(Default)]
struct History(Vec<String>);

impl History {
    fn add(&mut self, text: String) {
        if text.trim().is_empty() || text.len() > LONGEST_ENTRY || self.0.first() == Some(&text) {
            return;
        }
        self.remove(&text);
        self.0.insert(0, text);
        self.0.truncate(MOST_ENTRIES);
    }

    fn remove(&mut self, text: &str) {
        self.0.retain(|old| old != text);
    }

    fn clear(&mut self) {
        self.0.clear();
    }

    fn find(&self, words: &str) -> Vec<Item> {
        let words = words.trim().to_lowercase();
        self.0.iter().filter(|text| text.to_lowercase().contains(&words)).map(|text| row(text)).collect()
    }
}

fn row(text: &str) -> Item {
    let first_line = text.trim().lines().next().unwrap_or("");
    Item { description: text.to_string(), swatch: hex_color(text), ..Item::new(Kind::Clip, first_line, "") }
}

fn watch(history: Shared<History>, cx: &mut Context<Launcher>) {
    cx.spawn(async move |launcher, cx| {
        let (mut seen, mut looks) = (0, 0);
        loop {
            cx.background_executor().timer(PAUSE).await;
            let now = clipboard_version();
            if now != seen {
                (seen, looks) = (now, 2);
            }
            if looks == 0 {
                continue;
            }
            looks -= 1;
            let read = launcher.update(cx, |launcher, cx| {
                let is_on = launcher.services.settings.borrow().is_on(SETTING);
                let text = cx.read_from_clipboard().filter(|_| is_on).and_then(|copied| copied.text());
                text.filter(|text| *text != *launcher.services.secret.borrow())
            });
            match read {
                Ok(Some(text)) => history.borrow_mut().add(text),
                Ok(None) => {}
                Err(_) => break,
            }
        }
    })
    .detach();
}

struct ClipboardPage(Shared<History>);

impl Page for ClipboardPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &["c "]
    }

    fn placeholder(&self) -> &'static str {
        "Search clipboard history..."
    }

    fn empty_text(&self, _: &str) -> &'static str {
        if self.0.borrow().0.is_empty() { "Nothing copied yet" } else { "No results" }
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        self.0.borrow().find(query)
    }

    fn preview(&self, item: &Item, _: &mut Context<Launcher>) -> Option<Preview> {
        let text = &item.description;
        let facts = vec![
            ("Type", type_of(text).to_string()),
            ("Characters", text.chars().count().to_string()),
            ("Words", text.split_whitespace().count().to_string()),
        ];
        Some(Preview { content: PreviewContent::of_text(text), facts })
    }
}

fn type_of(text: &str) -> &'static str {
    match text.trim() {
        text if hex_color(text).is_some() => "Color",
        text if text.starts_with("http") && !text.contains(char::is_whitespace) => "Link",
        _ => "Text",
    }
}

struct ClipHandler(Shared<History>);

impl ItemHandler for ClipHandler {
    fn primary(&self) -> &'static str {
        "Paste"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        launcher.paste(item.description.clone(), window, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let (history, text) = (self.0.clone(), item.description.clone());
        let delete = Action::new("Delete Entry", "trash", move |launcher, _, cx| {
            history.borrow_mut().remove(&text);
            launcher.refresh(cx);
        });
        vec![Action::copy("Copy to Clipboard", item.description.clone()), delete.destructive()]
    }
}

#[cfg(test)]
mod tests {
    use super::{History, type_of};

    #[test]
    fn keeps_the_newest_first_without_doubles() {
        let mut history = History::default();
        ["one", "two", " ", "one"].iter().for_each(|text| history.add(text.to_string()));
        assert_eq!(history.0, ["one", "two"]);
        assert_eq!(history.find("TW").len(), 1);
    }

    #[test]
    fn knows_what_was_copied() {
        assert_eq!(type_of("#ff8800"), "Color");
        assert_eq!(type_of("https://example.com"), "Link");
        assert_eq!(type_of("https://example.com is nice"), "Text");
    }
}
