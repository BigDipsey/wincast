use std::rc::Rc;

use gpui_kit::*;

use crate::core::{KeyCapture, Launcher};

impl Launcher {
    pub fn start_capture(&mut self, capture: Rc<dyn KeyCapture>) {
        self.capture = Some(capture);
    }

    pub fn stop_capture(&mut self) {
        if let Some(capture) = self.capture.take() {
            capture.stop();
        }
        self.notice = None;
    }

    pub fn is_capturing(&self, name: &str) -> bool {
        self.capture.as_ref().is_some_and(|capture| capture.target() == name)
    }

    pub fn intercept(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(capture) = self.capture.clone() {
            cx.stop_propagation();
            return capture.key(stroke, self, cx);
        }
        let is_remove = stroke.key == "delete" && stroke.modifiers.control;
        if is_remove && self.question.is_none() && self.screen.is_none() {
            cx.stop_propagation();
            return self.remove_current(window, cx);
        }
        let has_popup = self.menu.is_some() || self.question.is_some();
        if let Some(screen) = self.screen.clone().filter(|_| !has_popup)
            && screen.key(stroke, self, window, cx)
        {
            cx.stop_propagation();
        }
        if !has_popup && self.screen.is_none() && self.page.clone().key(stroke, self, window, cx) {
            cx.stop_propagation();
        }
    }
}
