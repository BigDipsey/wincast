mod chat;
mod claude;

use std::rc::Rc;
use std::sync::mpsc::Receiver;

use crate::core::{Command, Features, Screen, Services, Setting};
use crate::ui::theme::PURPLE;
use chat::Chat;
use claude::Claude;

const NAME: &str = "Quick AI";
const MODEL: &str = "AI model";

#[derive(Clone, Default)]
pub struct Turn {
    pub question: String,
    pub answer: String,
    pub has_failed: bool,
}

pub enum Piece {
    Text(String),
    Error(String),
}

pub trait Assistant {
    fn models(&self) -> &'static [&'static str];

    fn ask(&self, turns: &[Turn], model: &str) -> Receiver<Piece>;
}

pub fn add(features: &mut Features, services: &Services) {
    let assistant: Rc<dyn Assistant> = Rc::new(Claude);
    let mut settings = services.setting_list.borrow_mut();
    settings.add(Setting::switch("AI", NAME, ("sparkles", PURPLE)));
    settings.add(Setting::choice("AI", MODEL, ("cpu", PURPLE), assistant.models()));

    let command =
        Command::new(NAME, ("sparkles", PURPLE), "claude chat ask frage", move |text, launcher, window, cx| {
            let chat = Rc::new(Chat::new(assistant.clone()));
            launcher.show_screen(chat.clone(), window, cx);
            chat.submit(text.trim().to_string(), launcher, window, cx);
        });
    services.commands.borrow_mut().add(command.setting(NAME).fallback());
    features.tab_command = Some(NAME);
}
