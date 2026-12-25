mod chat;
mod chats_page;
mod claude;
mod conversation;

use std::rc::Rc;
use std::sync::mpsc::Receiver;

use crate::core::{Command, Features, Kind, Screen, Services, Setting};
use crate::storage::{Settings, Turn};
use crate::ui::theme::{PURPLE, RED};
use chat::Chat;
use chats_page::{ChatHandler, ChatsPage};
use claude::Claude;
use conversation::Conversations;

const NAME: &str = "Quick AI";
const CHATS: &str = "AI Chats";
const MODEL: &str = "AI model";
const MODELS: [&str; 3] = ["Haiku", "Sonnet", "Opus"];

pub enum Piece {
    Text(String),
    Error(String),
}

pub trait Assistant {
    fn ask(&self, turns: &[Turn], model: &str) -> Receiver<Piece>;
}

fn ask_assistant(turns: &[Turn], settings: &Settings) -> Receiver<Piece> {
    let model = settings.get(MODEL, MODELS[0]);
    Claude.ask(turns, model)
}

fn answered(turns: &[Turn]) -> impl Iterator<Item = &Turn> {
    turns.iter().filter(|turn| !turn.has_failed && !turn.answer.is_empty())
}

pub fn add(features: &mut Features, services: &Services) {
    let conversations = Rc::new(Conversations::load());
    features.page(ChatsPage(conversations.clone()));
    features.handler(Kind::Chat, ChatHandler(conversations.clone()));

    let mut settings = services.setting_list.borrow_mut();
    settings.add(Setting::switch("AI", NAME, ("sparkles", PURPLE)));
    settings.add(Setting::choice("AI", MODEL, ("cpu", PURPLE), &MODELS));
    let cleared = conversations.clone();
    settings.add(Setting::action("AI", "Delete all AI chats", ("trash", RED), move |_, _| {
        cleared.clear();
        Ok(Some("AI chats deleted".to_string()))
    }));

    let mut commands = services.commands.borrow_mut();
    let chats = conversations.clone();
    let ask = Command::new(NAME, ("sparkles", PURPLE), "claude chat ask frage", move |text, launcher, window, cx| {
        let chat = Rc::new(Chat::new(Rc::default(), chats.clone()));
        launcher.show_screen(chat.clone(), window, cx);
        chat.submit(text.trim().to_string(), launcher, window, cx);
    });
    commands.add(ask.setting(NAME).fallback());
    let words = "claude resume letzter chat fortsetzen";
    let resume =
        Command::new("Continue Last Chat", ("rotate-ccw-clock", PURPLE), words, move |_, launcher, window, cx| {
            let conversation = conversations.latest().unwrap_or_default();
            launcher.show_screen(Rc::new(Chat::new(conversation, conversations.clone())), window, cx);
        });
    commands.add(resume.setting(NAME).not_suggested());
    let list = Command::page(CHATS, ("messages-square", PURPLE), "claude history verlauf", CHATS);
    commands.add(list.setting(NAME).not_suggested());
    features.tab_command = Some(NAME);
}
