use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Item, Launcher};

pub type Confirm = Rc<dyn Fn(&mut Launcher, &mut Window, &mut Context<Launcher>)>;

pub struct Question {
    pub item: Item,
    pub title: String,
    pub message: String,
    pub button: &'static str,
    pub confirm: Confirm,
}

impl Question {
    pub fn delete(item: &Item, confirm: Confirm) -> Self {
        let (title, message) = (format!("Delete \"{}\"?", item.name), "This can't be undone.".to_string());
        Question { item: item.clone(), title, message, button: "Delete", confirm }
    }
}

impl Launcher {
    pub fn ask(&mut self, question: Question, cx: &mut Context<Self>) {
        self.question = Some(question);
        cx.notify();
    }
}
