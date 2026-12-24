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

    pub fn intercept(&mut self, stroke: &Keystroke, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(capture) = self.capture.clone() {
            cx.stop_propagation();
            return capture.key(stroke, self, cx);
        }
    }
}
