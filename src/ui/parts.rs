use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::ui::color::{WHITE, readable};
use crate::ui::theme::{SWITCH_CONTRAST, Theme, theme};

const CORNER_GAP: f32 = 4.;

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
