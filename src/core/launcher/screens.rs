use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Launcher, Screen};

impl Launcher {
    pub fn show_screen(&mut self, screen: Rc<dyn Screen>, cx: &mut Context<Self>) {
        self.menu = None;
        self.notice = None;
        self.screen = Some(screen);
        cx.notify();
    }

    pub fn leave_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen.as_ref().is_some_and(|screen| screen.back(window, cx)) {
            return cx.notify();
        }
        self.close_screen(window, cx);
    }

    pub fn close_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.screen = None;
        self.set_text(self.query(cx), window, cx);
        self.refresh(cx);
    }
}
