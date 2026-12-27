use gpui_kit::*;

use crate::core::Launcher;

impl Launcher {
    pub fn intercept(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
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
