use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::Launcher;
use crate::ui::theme::*;

pub fn header(launcher: &Launcher) -> Div {
    let header = div().flex().flex_shrink_0().items_center().gap_2().h(px(56.)).px(px(16.)).text_lg();
    let header = header.child(symbol("search").size(px(18.)).text_color(rgba(MUTED)));
    header.child(div().flex_1().min_w_0().child(Input::new(&launcher.search).appearance(false)))
}
