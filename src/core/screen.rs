use gpui_kit::*;

use crate::core::{Action, Launcher};

pub enum Header {
    Title(String),
    Field { label: &'static str, placeholder: &'static str },
}

pub trait Screen {
    fn header(&self) -> Header;

    fn primary(&self) -> &'static str;

    fn primary_needs_ctrl(&self) -> bool {
        false
    }

    fn submit(&self, text: String, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>);

    fn key(&self, _: &Keystroke, _: &mut Launcher, _: &mut Window, _: &mut Context<Launcher>) -> bool {
        false
    }

    fn actions(&self) -> Vec<Action> {
        Vec::new()
    }

    fn render(&self, cx: &mut Context<Launcher>) -> Div;
}

pub trait KeyCapture {
    fn target(&self) -> &str;

    fn key(&self, stroke: &Keystroke, launcher: &mut Launcher, cx: &mut Context<Launcher>);

    fn stop(&self);
}
