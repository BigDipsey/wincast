use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Layout};
use crate::ui::theme::*;

pub fn bar(launcher: &Launcher, cx: &mut Context<Launcher>) -> Option<Div> {
    let needs_ctrl = launcher.screen.as_ref().is_some_and(|screen| screen.primary_needs_ctrl());
    let open = div()
        .id("primary")
        .flex()
        .items_center()
        .gap_2()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(launcher.primary()?))
        .when(needs_ctrl, |open| open.child(key("Ctrl")))
        .child(key_icon("corner-down-left"))
        .on_click(cx.listener(|launcher, _, window, cx| launcher.submit(window, cx)));
    let actions = div()
        .id("actions")
        .flex()
        .items_center()
        .gap_1()
        .child(div().mr_1().text_color(rgba(MUTED)).child("Actions"))
        .child(key("Ctrl"))
        .child(key("K"))
        .on_click(cx.listener(|launcher, _, _, cx| launcher.toggle_menu(cx)));
    let bar = pill(div().right(px(8.))).px_3().items_center().gap_4().text_xs().child(open);
    Some(bar.when(launcher.has_field(), |bar| bar.child(actions)))
}

pub fn menu_button(cx: &mut Context<Launcher>) -> Stateful<Div> {
    let line = |width: f32| div().w(px(width)).h(px(1.5)).rounded_full().bg(rgba(MUTED));
    pill(div().left(px(8.)))
        .id("menu")
        .flex_col()
        .justify_center()
        .gap(px(4.))
        .pl(px(10.))
        .w(px(36.))
        .hover(|button| button.bg(rgba(PILL_HOVER)))
        .child(line(14.))
        .child(line(9.))
        .on_click(cx.listener(|launcher, _, _, cx| launcher.toggle_menu(cx)))
}

pub fn status(launcher: &Launcher) -> Option<Div> {
    let is_grid = launcher.page.layout() == Layout::Grid;
    let name = launcher.current().filter(|_| is_grid).map(|item| item.description.clone());
    let text = div().max_w(px(400.)).truncate().child(launcher.notice.clone().or(name)?);
    let place = div().absolute().bottom(px(8.)).left(px(54.)).h(px(36.)).flex().items_center();
    Some(place.text_xs().text_color(rgba(MUTED)).child(text))
}

pub fn fade(width: f32) -> Div {
    let (clear, solid) = (rgba(BG & 0xffffff00), rgba(BG | 0xff));
    let gradient = linear_gradient(180., linear_color_stop(clear, 0.), linear_color_stop(solid, 1.));
    div().absolute().bottom(px(48.)).left_0().w(px(width)).h(px(28.)).bg(gradient)
}

fn pill(place: Div) -> Div {
    let pill = place.absolute().bottom(px(8.)).h(px(36.)).flex().rounded_full().bg(rgba(PILL));
    pill.border_1().border_color(rgba(LINE)).shadow_md().occlude()
}
