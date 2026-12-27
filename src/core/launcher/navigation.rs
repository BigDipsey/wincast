use std::rc::Rc;

use gpui_kit::*;

use super::Reveal;
use crate::core::{Launcher, Page};

impl Launcher {
    pub fn is_at_start(&self) -> bool {
        self.screen.is_none() && Rc::ptr_eq(&self.page, &self.features.pages[0])
    }

    pub fn go_to(&mut self, name: &str, text: String, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(page) = self.features.pages.iter().find(|page| page.name() == name).cloned() {
            self.go_to_page(page, text, window, cx);
        }
    }

    pub fn go_to_page(&mut self, page: Rc<dyn Page>, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.page.leave(cx);
        self.page = page;
        self.screen = None;
        self.set_text(text, window, cx);
        self.update_placeholder(window, cx);
        self.refresh(cx);
    }

    pub fn go_to_start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go_to_page(self.features.pages[0].clone(), String::new(), window, cx);
    }

    pub fn go_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = self.page.clone();
        match page.parent() {
            Some(parent) if self.screen.is_none() => {
                self.go_to(parent, String::new(), window, cx);
                self.refresh_and_select(|row| row.name == page.name(), cx);
                self.reveal = Reveal::Jump;
            }
            _ => self.go_to_start(window, cx),
        }
    }

    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let closes = self.services.settings.borrow().get("Escape key", "Go back") == "Close";
        if self.close_popups(cx) {
            return;
        }
        if self.screen.is_some() {
            return self.leave_screen(window, cx);
        }
        if closes || (self.is_at_start() && self.query(cx).is_empty()) {
            self.hide(window);
        } else if self.query(cx).is_empty() {
            self.go_up(window, cx);
        } else {
            self.set_text(String::new(), window, cx);
            self.refresh(cx);
        }
    }

    fn close_popups(&mut self, cx: &mut Context<Self>) -> bool {
        let had_menu = self.menu.take().is_some();
        let had_question = self.question.take().is_some();
        cx.notify();
        had_menu || had_question
    }

    pub fn backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.screen.is_some() || !self.query(cx).is_empty() || self.is_at_start() {
            return false;
        }
        self.go_up(window, cx);
        true
    }

    pub fn typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen.is_some() {
            return;
        }
        if self.is_at_start() {
            let text = self.query(cx);
            let is_on = |page: &Rc<dyn Page>| {
                page.setting().is_none_or(|setting| self.services.settings.borrow().is_on(setting))
            };
            let mut pages = self.features.pages.iter().filter(|page| is_on(page));
            let found = pages.find_map(|page| {
                let rest = page.prefixes().iter().find_map(|prefix| text.strip_prefix(prefix))?;
                Some((page.clone(), rest))
            });
            if let Some((page, rest)) = found {
                return self.go_to_page(page, rest.to_string(), window, cx);
            }
        }
        self.refresh(cx);
    }

    pub fn set_text(&self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.search.update(cx, |input, cx| {
            input.set_value(text, window, cx);
            input.focus(window, cx);
        });
    }

    pub fn update_placeholder(&self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.page.placeholder();
        self.search.update(cx, |input, cx| input.set_placeholder(text, window, cx));
    }
}
