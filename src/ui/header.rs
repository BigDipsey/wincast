use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::Launcher;
use crate::ui::parts::*;
use crate::ui::theme::*;

pub fn header(launcher: &Launcher, cx: &mut Context<Launcher>) -> Div {
    let header = div().flex().flex_shrink_0().items_center().gap_2().h(px(56.)).px(px(side(16., 12., 28.))).text_lg();
    let header = header.child(back_button(launcher, cx));
    if let Some(screen) = &launcher.screen {
        return header.child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(screen.title()));
    }
    let label = (!launcher.is_at_start()).then(|| chip(launcher.page.title()));
    let search = div().flex_1().min_w_0().child(Input::new(&launcher.search).appearance(false));
    header.children(label).child(search)
}

fn back_button(launcher: &Launcher, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let at_start = launcher.is_at_start();
    let icon = symbol(if at_start { "search" } else { "chevron-left" }).size(px(18.)).text_color(rgba(theme().muted));
    let button = div().id("back").flex().flex_shrink_0().items_center().justify_center().size(px(24.)).rounded(px(8.));
    button.child(icon).when(!at_start, |button| {
        button.hover(|button| button.bg(rgba(theme().selected))).on_click(cx.listener(|launcher, _, window, cx| {
            if launcher.screen.is_none() {
                launcher.go_up(window, cx);
            } else {
                launcher.leave_screen(window, cx);
            }
        }))
    })
}

fn chip(label: String) -> Div {
    let chip = div()
        .flex_shrink_0()
        .px_2()
        .py(px(3.))
        .rounded(px(8.))
        .bg(rgba(theme().selected))
        .border_1()
        .border_color(rgba(theme().line));
    chip.text_sm().text_color(rgba(theme().on_selection().text)).font_weight(FontWeight::MEDIUM).child(label)
}
