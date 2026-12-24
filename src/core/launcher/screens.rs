use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Header, Launcher, Screen};

impl Launcher {
    pub fn show_screen(&mut self, screen: Rc<dyn Screen>, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.notice = None;
        self.screen = Some(screen);
        if self.has_field() {
            self.set_text(String::new(), window, cx);
        }
        self.update_placeholder(window, cx);
        cx.notify();
    }

    pub fn close_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = if self.has_field() { String::new() } else { self.query(cx) };
        self.screen = None;
        self.set_text(text, window, cx);
        self.update_placeholder(window, cx);
        self.refresh(cx);
    }

    pub fn has_field(&self) -> bool {
        self.screen.as_ref().is_none_or(|screen| matches!(screen.header(), Header::Field { .. }))
    }

    pub fn screen_placeholder(&self) -> Option<&'static str> {
        match self.screen.as_ref()?.header() {
            Header::Field { placeholder, .. } => Some(placeholder),
            Header::Title(_) => None,
        }
    }
}
