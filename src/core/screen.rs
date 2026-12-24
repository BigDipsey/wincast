use gpui_kit::*;

use crate::core::Launcher;

pub trait KeyCapture {
    fn target(&self) -> &str;

    fn key(&self, stroke: &Keystroke, launcher: &mut Launcher, cx: &mut Context<Launcher>);

    fn stop(&self);
}
