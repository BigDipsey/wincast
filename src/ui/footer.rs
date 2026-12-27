use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Layout, Menu};
use crate::features::SETTINGS_SHORTCUT;
use crate::ui::parts::{self, PILL, at_bar, key, key_icon, pill, side};
use crate::ui::theme::*;

pub fn bar(launcher: &Launcher, cx: &mut Context<Launcher>) -> Option<Div> {
    let needs_ctrl = launcher.screen.as_ref().is_some_and(|screen| screen.primary_needs_ctrl());
    let open = div()
        .id("primary")
        .flex()
        .items_center()
        .gap_2()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(launcher.primary()?))
        .when(needs_ctrl, |open| open.child(key("Ctrl", theme())))
        .child(key_icon("corner-down-left", theme()))
        .on_click(cx.listener(|launcher, _, window, cx| launcher.submit(window, cx)));
    let actions = div()
        .id("actions")
        .flex()
        .items_center()
        .gap_1()
        .child(div().mr_1().text_color(rgba(theme().muted)).child("Actions"))
        .child(key("Ctrl", theme()))
        .child(key("K", theme()))
        .on_click(cx.listener(|launcher, _, _, cx| launcher.toggle_menu(Menu::Item, cx)));
    let bar = place(pill())
        .right(px(side(8., PILL / 2., 8. + PILL / 2.)))
        .px_3()
        .items_center()
        .gap_4()
        .text_xs()
        .child(open);
    Some(bar.when(launcher.screen.is_none(), |bar| bar.child(actions)))
}

pub fn menu_button(cx: &mut Context<Launcher>) -> Stateful<Div> {
    let line = |width: f32| div().w(px(width)).h(px(1.5)).rounded_full().bg(rgba(theme().muted));
    place(pill())
        .left(px(side(8., PILL / 2., 8. + PILL / 2.)))
        .id("menu")
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .pl(px(10.))
        .w(px(PILL))
        .hover(|button| button.bg(rgba(theme().pill_hover)))
        .child(line(14.))
        .child(line(9.))
        .on_click(cx.listener(|launcher, _, _, cx| launcher.toggle_menu(Menu::App, cx)))
}

pub fn settings_hint(cx: &mut Context<Launcher>) -> Stateful<Div> {
    let keys = SETTINGS_SHORTCUT.iter().map(|name| key(*name, theme()));
    let hint = div().id("settings").flex().flex_shrink_0().items_center().gap_1().text_xs();
    hint.text_color(rgba(theme().muted))
        .child(div().mr_1().child("Settings"))
        .children(keys)
        .on_click(cx.listener(|launcher, _, window, cx| launcher.go_to("Settings", String::new(), window, cx)))
}

pub fn start_hint(launcher: &Launcher, cx: &mut Context<Launcher>) -> Option<Div> {
    let is_free = launcher.is_at_start() && launcher.query(cx).is_empty() && launcher.notice.is_none();
    is_free.then(|| beside_menu().child(settings_hint(cx)))
}

fn beside_menu() -> Div {
    let place = at_bar(div().absolute(), 8.).left(px(side(8., PILL / 2., 8. + PILL / 2.) + 46.));
    place.h(px(PILL)).flex().items_center()
}

pub fn status(launcher: &Launcher) -> Option<Div> {
    let is_grid = launcher.page.layout() == Layout::Grid;
    let name = launcher.current().filter(|_| is_grid).map(|item| item.description.clone());
    let text = div().max_w(px(400.)).truncate().child(launcher.notice.clone().or(name)?);
    Some(beside_menu().text_xs().text_color(rgba(theme().muted)).child(text))
}

pub fn fade(width: f32) -> Div {
    at_bar(parts::fade(width, theme().is_above), 48.)
}

fn place(pill: Div) -> Div {
    at_bar(pill.absolute(), 8.)
}
