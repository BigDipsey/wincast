use std::sync::Arc;

use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::ui::color::{WHITE, readable};
use crate::ui::theme::{SWITCH_CONTRAST, Theme, theme};

const CORNER_GAP: f32 = 4.;
pub const PILL: f32 = 36.;

const LOGO: &str = include_str!("../../packaging/wincast.svg");

pub fn side(space: f32, radius: f32, distance: f32) -> f32 {
    space.max(space_beside(theme().corner, radius, distance))
}

fn space_beside(corner: f32, radius: f32, distance: f32) -> f32 {
    let (reach, depth) = (corner - radius - CORNER_GAP, corner - distance);
    if depth <= 0. {
        return 0.;
    }
    corner - radius - (reach.powi(2) - depth.powi(2)).max(0.).sqrt()
}

pub fn at_bar(element: Div, distance: f32) -> Div {
    if theme().is_above { element.top(px(distance)) } else { element.bottom(px(distance)) }
}

pub fn symbol(name: &str) -> Icon {
    Icon::empty().path(format!("icons/{name}.svg"))
}

pub fn logo(size: f32) -> Img {
    let sized = LOGO.replacen("<svg ", &format!("<svg width=\"{size}\" height=\"{size}\" "), 1);
    let logo = Image::from_bytes(ImageFormat::Svg, sized.into_bytes());
    img(Arc::new(logo)).flex_shrink_0().size(px(size))
}

pub fn tile((name, color): (&str, u32), size: f32) -> Div {
    let (top, bottom) = theme().tile();
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.24))
        .bg(linear_gradient(180., linear_color_stop(rgba(top), 0.), linear_color_stop(rgba(bottom), 1.)))
        .border_1()
        .border_color(rgba(theme().tone(0x1a)))
        .child(symbol(name).size(px(size * 0.56)).text_color(rgba(theme().icon(color))))
}

pub fn key(name: impl Into<SharedString>, theme: Theme) -> Div {
    key_box(theme).child(name.into())
}

pub fn key_icon(name: &str, theme: Theme) -> Div {
    key_box(theme).child(symbol(name).size(px(11.)).text_color(rgba(theme.muted)))
}

fn key_box(theme: Theme) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(px(18.))
        .min_w(px(18.))
        .px_1()
        .rounded(px(6.))
        .border_1()
        .border_color(rgba(theme.tone(0x33)))
        .text_xs()
        .text_color(rgba(theme.muted))
}

pub fn line(is_selected: bool, is_tall: bool) -> Div {
    let theme = if is_selected { theme().on_selection() } else { theme() };
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .min_h(px(38.))
        .px(px(10.))
        .when(is_tall, |line| line.py(px(8.)))
        .rounded(px(10.))
        .text_sm()
        .text_color(rgba(theme.text))
        .when(is_selected, |line| line.bg(rgba(theme.selected)))
        .when(!is_selected, |line| line.hover(|line| line.bg(rgba(theme.hover))))
}

pub fn section_title(name: impl Into<SharedString>, is_first: bool) -> Div {
    let title = div().flex_shrink_0().px(px(10.)).pt(px(if is_first { 4. } else { 12. })).pb(px(4.));
    title.text_xs().font_weight(FontWeight::MEDIUM).text_color(rgba(theme().muted)).child(name.into())
}

pub fn pill() -> Div {
    let pill = div().h(px(PILL)).flex().rounded_full().bg(rgba(theme().pill));
    pill.border_1().border_color(rgba(theme().line)).occlude()
}

pub fn popup() -> Div {
    let popup = div().p(px(6.)).rounded(px(16.)).shadow_lg().bg(rgba(theme().pill)).border_1();
    popup.border_color(rgba(theme().line)).text_sm().occlude()
}

pub fn popup_line(is_highlighted: bool) -> Div {
    let theme = theme().on_menu(is_highlighted);
    let line = div().flex().flex_shrink_0().items_center().gap(px(10.)).h(px(34.)).px(px(10.)).rounded(px(10.));
    line.text_color(rgba(theme.text))
        .when(is_highlighted, |line| line.bg(rgba(theme.selected)))
        .hover(|line| line.bg(rgba(theme.selected)))
}

pub fn fade(width: f32, is_above: bool) -> Div {
    let (clear, solid) = (rgba(theme().background & 0xffffff00), rgba(theme().background | 0xff));
    let angle = if is_above { 0. } else { 180. };
    let gradient = linear_gradient(angle, linear_color_stop(clear, 0.), linear_color_stop(solid, 1.));
    div().absolute().left_0().w(px(width)).h(px(28.)).bg(gradient)
}

pub fn explained(name: Div, explanation: &'static str, theme: Theme) -> Div {
    let explanation = div().text_xs().text_color(rgba(theme.muted)).child(explanation);
    div().flex_1().min_w_0().flex().flex_col().gap(px(2.)).child(name).child(explanation)
}

pub fn swatch(color: u32, size: f32, corner: f32) -> Div {
    let swatch = div().flex_shrink_0().size(px(size)).rounded(px(corner)).bg(rgba(color));
    swatch.border_1().border_color(rgba(theme().tone(0x33)))
}

pub fn switch(on: bool) -> Div {
    let knob = readable(WHITE, theme().accent, SWITCH_CONTRAST);
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .w(px(30.))
        .h(px(18.))
        .p(px(2.))
        .rounded_full()
        .bg(rgba(if on { theme().accent } else { theme().tone(0x2e) }))
        .when(on, |switch| switch.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(rgba(if on { knob } else { WHITE })))
}

#[cfg(test)]
mod tests {
    use super::space_beside;

    #[test]
    fn keeps_buttons_inside_the_corners() {
        assert_eq!(space_beside(0., 18., 26.), 0.);
        assert!(space_beside(26., 18., 26.) <= 8.);
        for corner in [30., 40., 60.] {
            let center = space_beside(corner, 18., 26.) + 18.;
            let distance = ((corner - center).powi(2) + (corner - 26.).powi(2)).sqrt();
            assert!(distance + 18. <= corner - 3.9, "{corner}");
        }
    }
}
