use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::ui::color::{WHITE, readable};
use crate::ui::theme::{GREEN, theme};

const HEIGHT: f32 = 54.;
const EDGE: f32 = 4.;
const LETTER_CONTRAST: f32 = 8.;
const SYSTEM: &str = if cfg!(windows) { "Win" } else { "Super" };

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stage {
    Done,
    Now,
    Later,
}

pub struct Cap<'a> {
    pub name: &'a str,
    pub stage: Stage,
}

pub struct Step<'a> {
    pub caps: Vec<Cap<'a>>,
    pub is_together: bool,
}

pub fn keys(steps: &[Step], held: &[&str]) -> Div {
    let mut line = div().flex().items_center().justify_center().gap_3();
    for (at, step) in steps.iter().enumerate() {
        if at > 0 {
            line = line.child(between("then").text_sm());
        }
        let mut caps = div().flex().items_center().gap(px(if step.is_together { 12. } else { 6. }));
        for (at, cap) in step.caps.iter().enumerate() {
            if at > 0 && step.is_together {
                caps = caps.child(between("+").text_xl());
            }
            caps = caps.child(draw(cap, held));
        }
        line = line.child(caps);
    }
    line
}

fn between(text: &'static str) -> Div {
    div().text_color(rgba(theme().muted)).child(text)
}

fn draw(cap: &Cap, held: &[&str]) -> Div {
    let theme = theme();
    let is_down = cap.stage == Stage::Now && held.contains(&cap.name);
    let light = if cap.stage == Stage::Done { GREEN } else { theme.accent };
    let (fill, line, text) = match cap.stage {
        Stage::Later => (theme.cell, theme.tone(0x26), theme.muted),
        Stage::Now if !is_down => (light & !0xff | 0x24, light, theme.text),
        _ => (light, light, readable(WHITE, light, LETTER_CONTRAST)),
    };
    let edge = if is_down { 1. } else { EDGE };
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .mt(px(EDGE - edge))
        .h(px(HEIGHT - EDGE + edge))
        .min_w(px(width(cap.name)))
        .px_3()
        .rounded(px(12.))
        .bg(rgba(fill))
        .border_1()
        .border_b(px(edge))
        .border_color(rgba(line))
        .text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgba(text))
        .child(label(cap.name))
}

fn width(name: &str) -> f32 {
    match name {
        "space" => 190.,
        "enter" => 96.,
        name if name.len() > 1 => 72.,
        _ => HEIGHT,
    }
}

fn label(name: &str) -> String {
    match name {
        "escape" => "Esc".to_string(),
        "super" => SYSTEM.to_string(),
        name => {
            let mut letters = name.chars();
            letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn writes_the_names_on_the_keys() {
        assert_eq!(["escape", "alt", "k", ","].map(label), ["Esc", "Alt", "K", ","]);
    }
}
