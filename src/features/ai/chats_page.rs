use std::rc::Rc;

use chrono::{DateTime, Local};
use gpui_kit::{Context, Window};

use super::CHATS;
use super::chat::Chat;
use super::conversation::{Conversation, Conversations};
use crate::core::{Action, Item, ItemHandler, Kind, Launcher, Page, Preview, PreviewContent};

pub struct ChatsPage(pub Rc<Conversations>);

impl Page for ChatsPage {
    fn name(&self) -> &'static str {
        CHATS
    }

    fn placeholder(&self) -> &'static str {
        "Search your chats..."
    }

    fn empty_text(&self, query: &str) -> &'static str {
        if query.is_empty() { "No chats yet" } else { "No results" }
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let query = query.trim().to_lowercase();
        let chats = self.0.all().into_iter().filter(|chat| chat.text().to_lowercase().contains(&query));
        chats.map(|chat| row(&chat)).collect()
    }

    fn preview(&self, item: &Item, _: &mut Context<Launcher>) -> Option<Preview> {
        let chat = self.0.get(&item.id())?;
        let facts = vec![("Questions", chat.turns.borrow().len().to_string()), ("Last used", date(&chat))];
        Some(Preview { content: PreviewContent::of_text(&chat.text()), facts })
    }
}

fn row(chat: &Conversation) -> Item {
    Item::new(Kind::Chat, chat.title(), chat.changed.get().to_string())
}

fn date(chat: &Conversation) -> String {
    let time = DateTime::from_timestamp_millis(chat.changed.get()).unwrap_or_default();
    time.with_timezone(&Local).format("%d.%m.%Y %H:%M").to_string()
}

pub struct ChatHandler(pub Rc<Conversations>);

impl ItemHandler for ChatHandler {
    fn primary(&self) -> &'static str {
        "Open Chat"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        if let Some(conversation) = self.0.get(&item.id()) {
            launcher.show_screen(Rc::new(Chat::new(conversation, self.0.clone())), window, cx);
        }
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let Some(conversation) = self.0.get(&item.id()) else { return Vec::new() };
        let conversations = self.0.clone();
        let copy = Action::copy("Copy Chat", conversation.text());
        let delete = Action::new("Delete Chat", "trash", move |launcher, _, cx| {
            conversations.remove(&conversation);
            launcher.refresh(cx);
        });
        vec![copy, delete.destructive()]
    }
}
