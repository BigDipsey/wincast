use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::Launcher;
use crate::ui::theme::*;

pub fn header(launcher: &Launcher, cx: &mut Context<Launcher>) -> Div {
    let header = div().flex().flex_shrink_0().items_center().gap_2().h(px(56.)).px(px(16.)).text_lg();
    let header = header.child(back_button(launcher, cx));
    let label = (!launcher.is_at_start()).then(|| launcher.page.title()).map(chip);
    header.children(label).child(div().flex_1().min_w_0().child(Input::new(&launcher.search).appearance(false)))
}

fn back_button(launcher: &Launcher, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let at_start = launcher.is_at_start();
    let icon = symbol(if at_start { "search" } else { "chevron-left" }).size(px(18.)).text_color(rgba(MUTED));
    let button = div().id("back").flex().flex_shrink_0().items_center().justify_center().size(px(24.)).rounded(px(8.));
    button.child(icon).when(!at_start, |button| {
        button.hover(|button| button.bg(rgba(SELECTED))).on_click(cx.listener(|launcher, _, window, cx| {
            launcher.go_to_start(window, cx);
        }))
    })
}

fn chip(label: String) -> Div {
    let chip =
        div().flex_shrink_0().px_2().py(px(3.)).rounded(px(8.)).bg(rgba(SELECTED)).border_1().border_color(rgba(LINE));
    chip.text_sm().font_weight(FontWeight::MEDIUM).child(label)
}
