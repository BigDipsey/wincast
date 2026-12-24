use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::Launcher;
use crate::ui::header;
use crate::ui::theme::*;

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let frame = div().relative().size_full().flex().flex_col().overflow_hidden().rounded(px(CORNER));
        let frame = frame.bg(rgba(BG)).text_color(rgba(TEXT)).border_1().border_color(rgba(LINE));
        frame.child(header::header(self))
    }
}
