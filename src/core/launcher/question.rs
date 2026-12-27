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

impl Question {
    pub fn new(
        item: &Item,
        title: impl Into<String>,
        message: impl Into<String>,
        button: &'static str,
        confirm: impl Fn(&mut Launcher, &mut Window, &mut Context<Launcher>) + 'static,
    ) -> Self {
        let (title, message) = (title.into(), message.into());
        Question { item: item.clone(), title, message, button, confirm: Rc::new(confirm) }
    }

    pub fn delete(item: &Item, confirm: impl Fn(&mut Launcher, &mut Window, &mut Context<Launcher>) + 'static) -> Self {
        Self::new(item, format!("Delete \"{}\"?", item.name), "This can't be undone.", "Delete", confirm)
    }
}

impl Launcher {
    pub fn ask(&mut self, question: Question, cx: &mut Context<Self>) {
        self.question = Some(question);
        cx.notify();
    }
}
