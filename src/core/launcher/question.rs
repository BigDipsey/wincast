use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Item, Launcher};

type Confirm = Rc<dyn Fn(&mut Launcher, &mut Window, &mut Context<Launcher>)>;

pub struct Question {
    pub item: Item,
    pub title: String,
    pub message: String,
    pub button: &'static str,
    pub confirm: Confirm,
}

impl Launcher {
    pub fn ask(&mut self, question: Question, cx: &mut Context<Self>) {
        self.question = Some(question);
        cx.notify();
    }
}
