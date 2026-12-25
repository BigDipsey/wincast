use std::cell::{Cell, RefCell};

use gpui_kit::component::{Icon, Theme as Components, ThemeMode};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::platform::Spot;
use crate::storage::{Look, load_look};

const SMALLEST: (f32, f32) = (500., 300.);
const LARGEST: (f32, f32) = (1600., 1200.);
const SOLID: u32 = 0xff;
const BLACK: u32 = 0x000000ff;
pub const WHITE: u32 = 0xffffffff;
const MOST_ROUND: f32 = 60.;
const CORNER_GAP: f32 = 4.;
const ICON_CONTRAST: f32 = 3.5;

thread_local! {
    static LOOK: RefCell<Look> = RefCell::default();
    static THEME: Cell<Theme> = Cell::new(Theme::read(&Look::default()).expect("the default theme is valid"));
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub background: u32,
    pub line: u32,
    pub selected: u32,
    pub hover: u32,
    pub cell: u32,
    pub pill: u32,
    pub pill_hover: u32,
    pub text: u32,
    pub soft: u32,
    pub muted: u32,
    pub faint: u32,
    pub accent: u32,
    pub border: f32,
    pub corner: f32,
    pub width: f32,
    pub height: f32,
    pub spot: Spot,
    pub is_above: bool,
}

pub fn theme() -> Theme {
    THEME.get()
}

pub fn look() -> Look {
    LOOK.with_borrow(Look::clone)
}

pub fn load_theme(cx: &mut App) -> Result<(), String> {
    let look = load_look()?;
    let theme = Theme::read(&look)?;
    LOOK.replace(look);
    THEME.set(theme);
    let mode = if theme.is_light() { ThemeMode::Light } else { ThemeMode::Dark };
    Components::change(mode, None, cx);
    Components::global_mut(cx).tokens.background = transparent_black().into();
    Ok(())
}

impl Theme {
    fn read(look: &Look) -> Result<Self, String> {
        let (background, text) = (color("background", &look.background)?, color("text", &look.text)?);
        let tone = |alpha: u32| text & !SOLID | alpha;
        let opacity = (look.opacity.clamp(0.1, 1.) * 255.).round() as u32;
        let spot = Spot::read(&look.position, look.margin);
        Ok(Theme {
            background: background & !SOLID | opacity,
            line: color("border", &look.border)?,
            selected: color("selection", &look.selection)?,
            hover: tone(0x0d),
            cell: tone(0x0b),
            pill: mix(background, text, 0.088),
            pill_hover: mix(background, text, 0.15),
            text,
            soft: tone(0xb3),
            muted: tone(0x99),
            faint: tone(0x66),
            accent: color("accent", &look.accent)?,
            border: look.border_width.clamp(0., 10.),
            corner: look.corner_radius.clamp(0., MOST_ROUND),
            width: look.width.clamp(SMALLEST.0, LARGEST.0),
            height: look.height.clamp(SMALLEST.1, LARGEST.1),
            spot: spot.ok_or_else(|| unknown("position", &look.position, "center, top, bottom left"))?,
            is_above: match look.results.to_lowercase().as_str() {
                "below" => false,
                "above" => true,
                other => return Err(unknown("results", other, "below, above")),
            },
        })
    }

    pub fn tone(self, alpha: u32) -> u32 {
        self.text & !SOLID | alpha
    }

    pub fn size(self) -> Size<Pixels> {
        size(px(self.width), px(self.height))
    }

    fn tile(self) -> (u32, u32) {
        let (background, text) = (self.background, self.text);
        match self.is_light() {
            true => (mix(background, WHITE, 0.8), mix(background, text, 0.07)),
            false => (mix(background, text, 0.167), mix(background, text, 0.055)),
        }
    }

    fn icon(self, color: u32) -> u32 {
        let (_, tile) = self.tile();
        let darker = (0..10).map(|step| mix(color, BLACK, step as f32 / 10.));
        darker.into_iter().find(|color| !self.is_light() || contrast(*color, tile) >= ICON_CONTRAST).unwrap_or(BLACK)
    }

    fn is_light(self) -> bool {
        self.background.to_be_bytes()[..3].iter().map(|part| u32::from(*part)).sum::<u32>() > 3 * 128
    }
}

fn unknown(name: &str, value: &str, examples: &str) -> String {
    format!("theme.json: {name} can't be \"{value}\", use for example {examples}")
}

fn color(name: &str, text: &str) -> Result<u32, String> {
    read_color(text).ok_or_else(|| unknown(name, text, "#19191b or #ffffff1a"))
}

pub fn read_color(text: &str) -> Option<u32> {
    let digits = text.trim().trim_start_matches('#');
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        6 => Some(value << 8 | SOLID),
        8 => Some(value),
        _ => None,
    }
}

fn contrast(a: u32, b: u32) -> f32 {
    let (a, b) = (brightness(a), brightness(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn brightness(color: u32) -> f32 {
    let parts = color.to_be_bytes().map(|part| (f32::from(part) / 255.).powf(2.2));
    parts[0] * 0.2126 + parts[1] * 0.7152 + parts[2] * 0.0722
}

fn mix(from: u32, to: u32, part: f32) -> u32 {
    let (from, to) = (from.to_be_bytes(), to.to_be_bytes());
    let mixed = |at: usize| (f32::from(from[at]) + (f32::from(to[at]) - f32::from(from[at])) * part).round() as u8;
    u32::from_be_bytes([mixed(0), mixed(1), mixed(2), 0xff])
}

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

pub fn key(name: impl Into<SharedString>) -> Div {
    key_box().child(name.into())
}

pub fn key_icon(name: &str) -> Div {
    key_box().child(symbol(name).size(px(11.)).text_color(rgba(theme().muted)))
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
        .border_color(rgba(theme().tone(0x33)))
        .text_xs()
        .text_color(rgba(theme().muted))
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
        .bg(rgba(if on { theme().accent } else { theme().tone(0x2e) }))
        .when(on, |switch| switch.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(rgba(0xffffffff)))
}

#[cfg(test)]
mod tests {
    use super::{BLUE, CYAN, GRAY, GREEN, INDIGO, ORANGE, PINK, PURPLE, RED, Theme, YELLOW, contrast, space_beside};
    use crate::storage::Look;

    #[test]
    fn derives_the_colors() {
        let theme = Theme::read(&Look::default()).unwrap();
        assert_eq!((theme.background, theme.pill, theme.muted), (0x19191bf2, 0x2c2c2eff, 0xf2f2f299));
        assert!(!theme.is_light() && !theme.is_above);
        let light = Look { background: "#ffffff".into(), results: "above".into(), ..Look::default() };
        assert!(Theme::read(&light).is_ok_and(|theme| theme.is_light() && theme.is_above));
    }

    #[test]
    fn keeps_icons_visible() {
        let light =
            Theme::read(&Look { background: "#ffffff".into(), text: "#222222".into(), ..Look::default() }).unwrap();
        for color in [GRAY, BLUE, CYAN, GREEN, YELLOW, ORANGE, RED, PINK, PURPLE, INDIGO] {
            assert!(contrast(light.icon(color), light.tile().0) >= 3.5);
            assert_eq!(Theme::read(&Look::default()).unwrap().icon(color), color);
        }
    }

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

    #[test]
    fn explains_mistakes() {
        let error = |look: Look| Theme::read(&look).err().unwrap();
        assert!(error(Look { text: "red".into(), ..Look::default() }).contains("text can't be \"red\""));
        assert!(error(Look { position: "moon".into(), ..Look::default() }).contains("position"));
    }

    #[test]
    fn keeps_a_usable_size() {
        let theme = Theme::read(&Look { width: 10., height: 9000., ..Look::default() }).unwrap();
        assert_eq!((theme.width, theme.height), (500., 1200.));
    }
}
