use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Item, Launcher, Reveal, Trailing};
use crate::ui::theme::*;

pub fn list(launcher: &mut Launcher, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let mut rows = Vec::new();
    let mut section = "";
    let mut selected_row = 0;
    for (index, item) in launcher.results.iter().enumerate() {
        if section != item.section {
            section = item.section;
            rows.push(title(section, rows.is_empty()).into_any_element());
        }
        if index == launcher.selected {
            selected_row = rows.len();
        }
        let row = row(launcher, index, item, cx);
        rows.push(row.into_any_element());
    }
    if rows.is_empty() {
        let text = launcher.page.empty_text(launcher.query(cx).trim());
        rows.push(
            div().flex().justify_center().pt(px(140.)).text_sm().text_color(rgba(MUTED)).child(text).into_any_element(),
        );
    }
    rows.push(div().flex_shrink_0().h(px(24.)).into_any_element());

    match std::mem::replace(&mut launcher.reveal, Reveal::No) {
        Reveal::No => {}
        _ if launcher.selected == 0 => launcher.scroll.scroll_to_item(0),
        Reveal::Up => launcher.scroll.scroll_to_item(selected_row.saturating_sub(1)),
        Reveal::Down => launcher.scroll.scroll_to_item(selected_row + 1),
    }
    let list = div().id("results").h_full().overflow_y_scroll().track_scroll(&launcher.scroll);
    list.flex().flex_col().px_2().children(rows)
}

fn title(section: &'static str, is_first: bool) -> Div {
    let title = div().flex_shrink_0().px(px(10.)).pt(px(if is_first { 4. } else { 12. })).pb(px(4.));
    title.text_xs().font_weight(FontWeight::MEDIUM).text_color(rgba(MUTED)).child(section)
}

fn row(launcher: &Launcher, index: usize, item: &Item, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let is_selected = index == launcher.selected;
    let name = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .flex()
        .items_center()
        .gap_2()
        .child(div().min_w_0().truncate().child(item.name.clone()));
    div()
        .id(index)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .h(px(38.))
        .px(px(10.))
        .rounded(px(10.))
        .text_sm()
        .when(is_selected, |row| row.bg(rgba(SELECTED)))
        .when(!is_selected, |row| row.hover(|row| row.bg(rgba(HOVER))))
        .on_click(cx.listener(move |launcher, _, window, cx| open(launcher, index, window, cx)))
        .child(tile(item.icon, 26.))
        .child(name)
        .child(trailing(item))
}

fn open(launcher: &mut Launcher, index: usize, window: &mut Window, cx: &mut Context<Launcher>) {
    launcher.menu = None;
    launcher.selected = index;
    launcher.submit(window, cx);
}

fn trailing(item: &Item) -> Div {
    let end = div().flex().flex_shrink_0().items_center().gap_1().text_xs().text_color(rgba(MUTED));
    match item.trailing {
        Trailing::Switch(on) => end.child(switch(on)),
        Trailing::Open => end.child(symbol("chevron-right").size(px(14.))),
        Trailing::Choice => end.child(item.description.clone()).child(symbol("chevrons-up-down").size(px(12.))),
        Trailing::Label => end.child(div().ml_1().child(item.kind.info().label)),
    }
}
