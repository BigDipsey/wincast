use gpui_kit::component::Icon;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub const WIDTH: f32 = 750.;
pub const HEIGHT: f32 = 475.;
pub const CORNER: f32 = 26.;

pub const BG: u32 = 0x19191bf2;
pub const LINE: u32 = 0xffffff1f;
pub const SELECTED: u32 = 0xffffff1a;
pub const HOVER: u32 = 0xffffff0d;
pub const CELL: u32 = 0xffffff0b;
pub const PILL: u32 = 0x2c2c2fff;
pub const PILL_HOVER: u32 = 0x3a3a3eff;
pub const TEXT: u32 = 0xf2f2f2ff;
pub const SOFT: u32 = 0xffffffb3;
pub const MUTED: u32 = 0xffffff99;
pub const FAINT: u32 = 0xffffff66;

pub const GRAY: u32 = 0xc7c7ccff;
pub const BLUE: u32 = 0x4c9dffff;
pub const CYAN: u32 = 0x5ac8f5ff;
pub const GREEN: u32 = 0x3fd968ff;
pub const YELLOW: u32 = 0xffd60aff;
pub const ORANGE: u32 = 0xff9f3aff;
pub const RED: u32 = 0xff5a50ff;
pub const PINK: u32 = 0xff5c8aff;
pub const PURPLE: u32 = 0xc77dffff;
pub const INDIGO: u32 = 0x8583ffff;

pub fn symbol(name: &str) -> Icon {
    Icon::empty().path(format!("icons/{name}.svg"))
}

pub fn tile((name, color): (&str, u32), size: f32) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.24))
        .bg(linear_gradient(180., linear_color_stop(rgba(0x3d3d41ff), 0.), linear_color_stop(rgba(0x252528ff), 1.)))
        .border_1()
        .border_color(rgba(0xffffff1a))
        .child(symbol(name).size(px(size * 0.56)).text_color(rgba(color)))
}

pub fn key(name: impl Into<SharedString>) -> Div {
    key_box().child(name.into())
}

pub fn key_icon(name: &str) -> Div {
    key_box().child(symbol(name).size(px(11.)).text_color(rgba(MUTED)))
}

fn key_box() -> Div {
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
        .border_color(rgba(0xffffff33))
        .text_xs()
        .text_color(rgba(MUTED))
}

pub fn switch(on: bool) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .w(px(30.))
        .h(px(18.))
        .p(px(2.))
        .rounded_full()
        .bg(rgba(if on { BLUE } else { 0xffffff2e }))
        .when(on, |switch| switch.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(rgba(0xffffffff)))
}
