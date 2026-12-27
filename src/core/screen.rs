use gpui_kit::*;

use crate::core::Launcher;

pub trait Screen {
    fn title(&self) -> String;

    fn primary(&self) -> &'static str;

    fn primary_needs_ctrl(&self) -> bool {
        false
    }

    fn submit(&self, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>);

    fn key(&self, _: &Keystroke, _: &mut Launcher, _: &mut Window, _: &mut Context<Launcher>) -> bool {
        false
    }

    fn hotkey(&self, _: &mut Context<Launcher>) -> bool {
        false
    }

    fn back(&self, _: &mut Window, _: &mut Context<Launcher>) -> bool {
        false
    }

    fn is_kept(&self) -> bool {
        false
    }

    fn render(&self, cx: &mut Context<Launcher>) -> Div;
}

pub trait KeyCapture {
    fn target(&self) -> &str;

    fn key(&self, stroke: &Keystroke, launcher: &mut Launcher, cx: &mut Context<Launcher>);

    fn stop(&self);
}
