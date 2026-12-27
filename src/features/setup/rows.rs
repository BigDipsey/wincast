use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Icon, Launcher, Services, Setting, Trailing};
use crate::features::look::{LookOption, apply};
use crate::ui::color::read_color;
use crate::ui::parts::{explained, swatch, switch, symbol, tile};
use crate::ui::theme::{PINK, Theme, look};

pub enum Row {
    Look(&'static LookOption),
    Setting(Setting),
}

impl Row {
    pub fn name(&self) -> &'static str {
        match self {
            Row::Look(option) => option.name,
            Row::Setting(setting) => setting.name,
        }
    }

    pub fn change(
        &self,
        is_forward: bool,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) -> Result<(), String> {
        match self {
            Row::Look(option) => apply(option, option.next(&look(), is_forward), launcher, window, cx),
            Row::Setting(setting) => setting.change(is_forward, launcher, cx).map(|_| ()),
        }
    }

    pub fn icon(&self, services: &Services) -> Icon {
        match self {
            Row::Look(option) => (option.icon, PINK),
            Row::Setting(setting) => setting.row(&services.settings.borrow()).icon,
        }
    }

    pub fn explanation(&self, services: &Services) -> &'static str {
        match self {
            Row::Look(_) => "",
            Row::Setting(setting) => setting.row(&services.settings.borrow()).explanation,
        }
    }

    pub fn value(&self, services: &Services) -> Value {
        match self {
            Row::Look(option) => {
                let look = look();
                let color = read_color(&option.value(&look)).filter(|_| option.is_color);
                Value::Choice(option.label(&look), color)
            }
            Row::Setting(setting) => {
                let row = setting.row(&services.settings.borrow());
                match row.trailing {
                    Trailing::Switch(is_on) => Value::Switch(is_on),
                    _ => Value::Choice(row.description, None),
                }
            }
        }
    }
}

pub enum Value {
    Switch(bool),
    Choice(String, Option<u32>),
}

pub fn row(icon: Icon, name: &'static str, explanation: &'static str, is_selected: bool, theme: Theme) -> Div {
    let name = div().flex_1().min_w_0().truncate().child(name);
    let name = if explanation.is_empty() { name } else { explained(name, explanation, theme) };
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .min_h(px(40.))
        .px(px(10.))
        .when(!explanation.is_empty(), |row| row.py(px(8.)))
        .rounded(px(10.))
        .text_sm()
        .text_color(rgba(theme.text))
        .when(is_selected, |row| row.bg(rgba(theme.selected)))
        .when(!is_selected, |row| row.hover(|row| row.bg(rgba(theme.hover))))
        .child(tile(icon, 26.))
        .child(name)
}

pub fn value(value: Value, theme: Theme) -> Div {
    let place = div().flex().flex_shrink_0().items_center().gap_2();
    match value {
        Value::Switch(is_on) => place.child(switch(is_on)),
        Value::Choice(text, color) => {
            let color = color.map(|color| swatch(color, 14., 4.));
            place.children(color).child(div().text_color(rgba(theme.muted)).child(text))
        }
    }
}

pub fn arrow(id: (&'static str, usize), name: &'static str, theme: Theme) -> Stateful<Div> {
    let button = div().id(id).flex().items_center().justify_center().size(px(24.)).rounded(px(7.));
    let button = button.bg(rgba(theme.tone(0x0b))).hover(|button| button.bg(rgba(theme.tone(0x1a))));
    button.child(symbol(name).size(px(14.)).text_color(rgba(theme.muted)))
}
