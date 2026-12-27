use gpui_kit::prelude::*;
use gpui_kit::*;

use super::options::palette_colors;
use crate::ui::color::read_color;
use crate::ui::theme::theme;

pub fn theme_card(name: &'static str, is_selected: bool) -> Div {
    let [background, text, accent, selection, _] =
        palette_colors(name).unwrap_or_default().map(|color| read_color(color).unwrap_or_default());
    let line = |width: f32, color: u32| div().w(relative(width)).h(px(5.)).rounded_full().bg(rgba(color));
    let picked = div().p(px(5.)).rounded(px(5.)).bg(rgba(selection)).child(line(0.5, text));
    div()
        .flex()
        .flex_col()
        .justify_between()
        .p_3()
        .rounded(px(12.))
        .bg(rgba(background))
        .text_color(rgba(text))
        .border_2()
        .border_color(rgba(if is_selected { theme().accent } else { theme().line }))
        .hover(|card| card.opacity(0.9))
        .child(div().flex().flex_col().gap(px(6.)).child(line(0.35, accent)).child(picked).child(line(0.7, text)))
        .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(name))
}
