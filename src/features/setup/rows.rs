use gpui_kit::prelude::*;
use gpui_kit::*;

use super::tips::{Favorite, Tip};
use crate::core::{Icon, Launcher, Services, Setting};
use crate::ui::parts::{explained, key, switch, tile};
use crate::ui::theme::Theme;

pub enum Row {
    Tip(&'static Tip),
    Hotkey(&'static Favorite),
    Setting(Setting),
}

impl Row {
    pub fn name(&self) -> &'static str {
        match self {
            Row::Tip(tip) => tip.text,
            Row::Hotkey(favorite) => favorite.name,
            Row::Setting(setting) => setting.name,
        }
    }

    pub fn change(&self, launcher: &mut Launcher, cx: &mut Context<Launcher>) -> Result<(), String> {
        match self {
            Row::Tip(_) => Ok(()),
            Row::Hotkey(favorite) => favorite.change(&mut launcher.services.hotkeys.borrow_mut()),
            Row::Setting(setting) => {
                let is_on = launcher.services.settings.borrow().is_on(setting.name);
                setting.set(if is_on { "Off" } else { "On" }, launcher, cx).map(|_| ())
            }
        }
    }

    pub fn icon(&self) -> Icon {
        match self {
            Row::Tip(tip) => tip.icon,
            Row::Hotkey(favorite) => favorite.icon,
            Row::Setting(setting) => setting.icon,
        }
    }

    pub fn explanation(&self) -> &'static str {
        match self {
            Row::Tip(_) => "",
            Row::Hotkey(favorite) => favorite.help,
            Row::Setting(setting) => setting.explanation,
        }
    }

    pub fn value(&self, services: &Services) -> Value {
        match self {
            Row::Tip(tip) => Value::Text(tip.result),
            Row::Hotkey(favorite) => {
                let hotkeys = services.hotkeys.borrow();
                Value::Keys(favorite.keys(&hotkeys), favorite.is_on(&hotkeys))
            }
            Row::Setting(setting) => Value::Switch(services.settings.borrow().is_on(setting.name)),
        }
    }
}

pub enum Value {
    Text(&'static str),
    Keys(String, bool),
    Switch(bool),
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
        Value::Text(text) => place.child(div().text_color(rgba(theme.muted)).child(text)),
        Value::Keys(keys, is_on) => {
            let keys = keys.split(" + ").map(|name| key(name.to_string(), theme)).collect::<Vec<_>>();
            place.children(keys).child(div().ml_2().child(switch(is_on)))
        }
        Value::Switch(is_on) => place.child(switch(is_on)),
    }
}
