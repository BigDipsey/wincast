use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Icon, Launcher, Services, Setting, Trailing};
use crate::features::look::{LookOption, apply};
use crate::ui::theme::{PINK, look, read_color, switch, symbol, theme, tile};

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

pub fn row(icon: Icon, name: &'static str, is_selected: bool) -> Div {
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .h(px(40.))
        .px(px(10.))
        .rounded(px(10.))
        .text_sm()
        .when(is_selected, |row| row.bg(rgba(theme().selected)))
        .when(!is_selected, |row| row.hover(|row| row.bg(rgba(theme().hover))))
        .child(tile(icon, 26.))
        .child(div().flex_1().min_w_0().truncate().child(name))
}

pub fn value(value: Value) -> Div {
    let place = div().flex().flex_shrink_0().items_center().gap_2();
    match value {
        Value::Switch(is_on) => place.child(switch(is_on)),
        Value::Choice(text, color) => {
            let swatch = |color| {
                let swatch = div().size(px(14.)).rounded(px(4.)).border_1().border_color(rgba(theme().line));
                swatch.bg(rgba(color))
            };
            place.children(color.map(swatch)).child(div().text_color(rgba(theme().muted)).child(text))
        }
    }
}

pub fn arrow(id: (&'static str, usize), name: &'static str) -> Stateful<Div> {
    let button = div().id(id).flex().items_center().justify_center().size(px(24.)).rounded(px(7.));
    let button = button.bg(rgba(theme().cell)).hover(|button| button.bg(rgba(theme().selected)));
    button.child(symbol(name).size(px(14.)).text_color(rgba(theme().muted)))
}
