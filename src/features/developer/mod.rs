mod encodings;
mod json;
mod random;
mod text;
mod time;
mod tools;

use gpui_kit::{ClipboardItem, Context, Window};

use crate::core::{
    Action, AnswerSource, Command, EXTRAS, Features, Item, ItemHandler, Kind, Launcher, Page, Preview, PreviewContent,
    Services, Setting, Shared, shared,
};
use crate::ui::theme::CYAN;
use encodings::EncodingPage;
use tools::{Hit, TOOLS, direct, find};

const NAME: &str = "Developer Tools";
const SETTING: &str = "Developer tools";
const HELP: &str = "Try uuid, password 24, base64 hello, sha256 hello or timestamp 1700000000. Developer Tools also works \
                    with what you copied.";
const WORDS: &str = "uuid password passwort json format jwt timestamp zeitstempel date datum";
const SECRET: &str = "secret";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page(NAME, ("code-xml", CYAN), WORDS, NAME);
    services.commands.borrow_mut().add(command.setting(SETTING));
    let setting = Setting::switch(EXTRAS, SETTING, ("code-xml", CYAN)).off().explain(HELP);
    services.setting_list.borrow_mut().add(setting);
    services.catalog.borrow_mut().add_answers(DirectAnswers);
    let words = "encode decode encoding tabelle hash md5 sha1 sha256 sha512 base64 hex binary url html unicode rot13";
    let table = Command::page(encodings::NAME, ("binary", CYAN), words, encodings::NAME);
    services.commands.borrow_mut().add(table.setting(SETTING));
    let clipboard = Clipboard(shared(None));
    features.page(EncodingPage(clipboard.clone()));
    features.page(ToolPage(clipboard));
    features.handler(Kind::Tool, ToolHandler);
}

struct DirectAnswers;

impl AnswerSource for DirectAnswers {
    fn answers(&self, query: &str) -> Vec<Item> {
        let answer = direct(query).map(|hit| {
            let question = if hit.input.is_empty() { hit.tool.name.to_string() } else { hit.input.clone() };
            Item { is_card: true, name: question, ..row(hit) }
        });
        answer.into_iter().collect()
    }
}

fn row(hit: Hit) -> Item {
    Item {
        description: hit.result.unwrap_or_default(),
        explanation: "",
        subtitle: hit.input,
        icon: (hit.tool.icon, CYAN),
        section: if hit.tool.is_generator { "Generate" } else { "Convert" },
        setting: Some(SETTING),
        can_have_hotkey: false,
        ..Item::new(Kind::Tool, hit.tool.name, if hit.tool.is_secret { SECRET } else { hit.tool.name })
    }
}

#[derive(Clone)]
pub struct Clipboard(Shared<Option<String>>);

impl Clipboard {
    pub fn text(&self, cx: &mut Context<Launcher>) -> String {
        let read = || cx.read_from_clipboard().and_then(|copied| copied.text()).unwrap_or_default();
        self.0.borrow_mut().get_or_insert_with(read).clone()
    }

    pub fn forget(&self) {
        *self.0.borrow_mut() = None;
    }
}

struct ToolPage(Clipboard);

impl Page for ToolPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &["dev "]
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn placeholder(&self) -> &'static str {
        "Search a tool or type some text..."
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        find(query, &self.0.text(cx)).into_iter().map(row).collect()
    }

    fn follows_background_changes(&self) -> bool {
        false
    }

    fn preview(&self, item: &Item, _: &mut Context<Launcher>) -> Option<Preview> {
        let is_empty = item.description.is_empty();
        let text = if is_empty { needs(item) } else { &item.description };
        let mut facts = Vec::new();
        if !item.subtitle.is_empty() {
            facts.push(("From", item.subtitle.lines().next().unwrap_or_default().to_string()));
        }
        if !is_empty {
            facts.push(("Characters", item.description.chars().count().to_string()));
        }
        Some(Preview { content: PreviewContent::Text(text.to_string()), facts })
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        self.0.forget();
    }
}

fn needs(item: &Item) -> &'static str {
    TOOLS.iter().find(|tool| tool.name == item.name).map_or("", |tool| tool.needs)
}

struct ToolHandler;

impl ItemHandler for ToolHandler {
    fn primary(&self) -> &'static str {
        "Copy Result"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        if item.description.is_empty() {
            return launcher.say(needs(item), cx);
        }
        keep_secret(item, launcher);
        cx.write_to_clipboard(ClipboardItem::new_string(item.description.clone()));
        launcher.hide(window);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        if item.description.is_empty() {
            return Vec::new();
        }
        let item = item.clone();
        vec![Action::new("Paste Result", "clipboard", move |launcher, window, cx| {
            keep_secret(&item, launcher);
            launcher.paste(item.description.clone(), window, cx);
        })]
    }
}

fn keep_secret(item: &Item, launcher: &mut Launcher) {
    if item.id() == SECRET {
        *launcher.services.secret.borrow_mut() = item.description.clone();
    }
}
