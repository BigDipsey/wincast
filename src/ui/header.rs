use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Header, Launcher};
use crate::ui::theme::*;

pub fn header(launcher: &Launcher, cx: &mut Context<Launcher>) -> Div {
    let header = div().flex().flex_shrink_0().items_center().gap_2().h(px(56.)).px(px(side(16., 12., 28.))).text_lg();
    let header = header.child(back_button(launcher, cx));
    let label = match launcher.screen.as_ref().map(|screen| screen.header()) {
        Some(Header::Title(title)) => {
            return header.child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(title));
        }
        Some(Header::Field { label, .. }) => Some(label.to_string()),
        None if launcher.is_at_start() => None,
        None => Some(launcher.page.title()),
    };
    let label = label.map(chip);
    let tab_command = launcher.tab_command().filter(|_| launcher.is_at_start());
    header
        .children(label)
        .child(div().flex_1().min_w_0().child(Input::new(&launcher.search).appearance(false)))
        .when_some(tab_command, |header, command| {
            let hint = div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgba(theme().muted))
                .child(command.item.name);
            header.child(hint).child(key_icon("arrow-right-to-line"))
        })
}

fn back_button(launcher: &Launcher, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let at_start = launcher.is_at_start();
    let icon = symbol(if at_start { "search" } else { "chevron-left" }).size(px(18.)).text_color(rgba(theme().muted));
    let button = div().id("back").flex().flex_shrink_0().items_center().justify_center().size(px(24.)).rounded(px(8.));
    button.child(icon).when(!at_start, |button| {
        button.hover(|button| button.bg(rgba(theme().selected))).on_click(cx.listener(|launcher, _, window, cx| {
            if launcher.has_field() {
                launcher.go_up(window, cx);
            } else {
                launcher.close_screen(window, cx);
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
    chip.text_sm().font_weight(FontWeight::MEDIUM).child(label)
}
