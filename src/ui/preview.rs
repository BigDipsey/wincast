use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Preview, PreviewContent};
use crate::ui::color::WHITE;
use crate::ui::parts::*;
use crate::ui::theme::*;

const PLAY: u32 = 0x000000a0;

pub fn preview(preview: Preview) -> Div {
    let facts = preview.facts.into_iter().enumerate().map(|(at, (label, value))| {
        div()
            .flex()
            .justify_between()
            .gap_4()
            .py(px(5.))
            .when(at > 0, |line| line.border_t_1().border_color(rgba(theme().line)))
            .child(div().flex_shrink_0().text_color(rgba(theme().muted)).child(label))
            .child(div().min_w_0().truncate().child(value))
    });
    let title =
        div().flex_shrink_0().font_weight(FontWeight::MEDIUM).text_color(rgba(theme().muted)).child("Information");
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .gap_2()
        .px_4()
        .pb_1()
        .border_l_1()
        .border_color(rgba(theme().line))
        .text_xs()
        .child(div().flex_1().min_h_0().overflow_hidden().child(content(preview.content)))
        .child(title)
        .child(div().flex_shrink_0().flex().flex_col().children(facts))
}

fn content(content: PreviewContent) -> Div {
    let center =
        div().size_full().flex().flex_col().items_center().justify_center().gap_2().text_color(rgba(theme().muted));
    match content {
        PreviewContent::Text(text) => div().size_full().overflow_hidden().child(text),
        PreviewContent::Color(color) => div().size_full().rounded(px(10.)).bg(rgba(color)),
        PreviewContent::Picture { path, is_video } => {
            let picture = img(path).max_w_full().max_h_full().object_fit(ObjectFit::ScaleDown).rounded(px(10.));
            center.relative().child(picture).when(is_video, |center| center.child(play_button()))
        }
        PreviewContent::Loading => center.child("Loading..."),
        PreviewContent::Nothing(icon) => center.child(tile(icon, 56.)).child("No preview"),
    }
}

fn play_button() -> Div {
    let button = div().size(px(48.)).flex().items_center().justify_center().rounded_full().bg(rgba(PLAY));
    let button = button.child(symbol("play").size(px(22.)).text_color(rgba(WHITE)));
    div().absolute().inset_0().flex().items_center().justify_center().child(button)
}
