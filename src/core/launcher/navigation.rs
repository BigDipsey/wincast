use std::rc::Rc;

use gpui_kit::*;

use crate::core::Launcher;

impl Launcher {
    pub fn is_at_start(&self) -> bool {
        Rc::ptr_eq(&self.page, &self.features.pages[0])
    }

    pub fn typed(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.refresh(cx);
    }

    pub fn update_placeholder(&self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.page.placeholder();
        self.search.update(cx, |input, cx| input.set_placeholder(text, window, cx));
    }
}
