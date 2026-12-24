use gpui_kit::*;

use crate::core::{Item, Launcher};

pub trait ItemHandler {
    fn primary(&self) -> &'static str;

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>);

    fn is_permanent(&self) -> bool {
        true
    }
}
