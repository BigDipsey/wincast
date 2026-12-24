use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Item, Launcher, Reveal, Trailing};
use crate::platform::pretty_keys;
use crate::ui::theme::*;

const CARD_SELECTED: u32 = 0xffffff24;

pub fn list(launcher: &mut Launcher, is_narrow: bool, cx: &mut Context<Launcher>) -> Stateful<Div> {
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
        let row =
            if item.is_card { card(launcher, index, item, cx) } else { row(launcher, index, item, is_narrow, cx) };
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

fn row(launcher: &Launcher, index: usize, item: &Item, is_narrow: bool, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let is_selected = index == launcher.selected;
    let subtitle = div().flex_shrink_0().max_w(px(260.)).truncate().text_xs().text_color(rgba(FAINT));
    let name = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .flex()
        .items_center()
        .gap_2()
        .child(div().min_w_0().truncate().child(item.name.clone()))
        .when(!is_narrow, |name| name.child(subtitle.child(item.subtitle.clone())));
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
        .child(launcher.icons.show(item, 26.))
        .child(name)
        .when(!is_narrow, |row| row.child(trailing(launcher, item)))
}

fn open(launcher: &mut Launcher, index: usize, window: &mut Window, cx: &mut Context<Launcher>) {
    launcher.menu = None;
    launcher.selected = index;
    launcher.submit(window, cx);
}

fn trailing(launcher: &Launcher, item: &Item) -> Div {
    let end = div().flex().flex_shrink_0().items_center().gap_1().text_xs().text_color(rgba(MUTED));
    let field =
        |color: u32| div().h(px(22.)).px_2().flex().items_center().rounded(px(6.)).border_1().border_color(rgba(color));
    match item.trailing {
        Trailing::Switch(on) => end.child(switch(on)),
        Trailing::Open => end.child(symbol("chevron-right").size(px(14.))),
        Trailing::Choice => end.child(item.description.clone()).child(symbol("chevrons-up-down").size(px(12.))),
        Trailing::Keys if launcher.is_capturing(&item.name) => {
            end.child(field(BLUE).text_color(rgba(TEXT)).child("Press keys..."))
        }
        Trailing::Keys if item.description.is_empty() => {
            end.child(field(LINE).text_color(rgba(FAINT)).child("Record Hotkey"))
        }
        Trailing::Keys => end.children(keys(&item.description)),
        Trailing::Label => end.children(hotkey(launcher, item)).child(div().ml_1().child(item.kind.info().label)),
    }
}

fn hotkey(launcher: &Launcher, item: &Item) -> Vec<Div> {
    let hotkeys = launcher.services.hotkeys.borrow();
    hotkeys.of(&item.name).filter(|_| item.can_have_hotkey).map(|set| keys(&pretty_keys(set))).unwrap_or_default()
}

fn keys(text: &str) -> Vec<Div> {
    text.split(" + ").map(|name| key(name.to_string())).collect()
}

fn card(launcher: &Launcher, index: usize, item: &Item, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let side = |text: &str, label: &'static str| {
        let label = div().px_2().rounded(px(5.)).bg(rgba(SELECTED)).text_xs().text_color(rgba(MUTED)).child(label);
        let text = div().max_w_full().truncate().text_xl().font_weight(FontWeight::SEMIBOLD).child(text.to_string());
        div().flex_1().min_w_0().flex().flex_col().items_center().gap_2().child(text).child(label)
    };
    let color = if index == launcher.selected { CARD_SELECTED } else { CELL };
    div()
        .id(index)
        .flex()
        .flex_shrink_0()
        .items_center()
        .h(px(100.))
        .px_4()
        .rounded(px(10.))
        .bg(rgba(color))
        .on_click(cx.listener(move |launcher, _, window, cx| open(launcher, index, window, cx)))
        .child(side(&item.name, "Question"))
        .child(symbol("arrow-right").size(px(16.)).text_color(rgba(FAINT)))
        .child(side(&item.description, "Answer"))
}
