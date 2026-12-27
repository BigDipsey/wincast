use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Item, Launcher, Reveal, Trailing};
use crate::platform::pretty_keys;
use crate::ui::parts::*;
use crate::ui::theme::*;

const CONTEXT: usize = 3;
const VALUE_NAME: f32 = 130.;
const CARD_SELECTED: u32 = 0x24;

pub fn list(launcher: &mut Launcher, is_narrow: bool, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let is_above = theme().is_above;
    let mut order: Vec<usize> = (0..launcher.results.len()).collect();
    if is_above {
        order.reverse();
    }
    let mut rows = vec![div().flex_shrink_0().when(is_above, |space| space.flex_1().min_h(px(24.))).into_any_element()];
    let mut section = "";
    let mut selected_row = 0;
    for index in order {
        let item = &launcher.results[index];
        if section != item.section {
            section = item.section;
            rows.push(title(section, rows.len() == 1).into_any_element());
        }
        if index == launcher.selected {
            selected_row = rows.len();
        }
        let row =
            if item.is_card { card(launcher, index, item, cx) } else { row(launcher, index, item, is_narrow, cx) };
        rows.push(row.into_any_element());
    }
    if launcher.results.is_empty() {
        let text = launcher.page.empty_text(launcher.query(cx).trim());
        let text = div().flex().justify_center().py(px(140.)).text_sm().text_color(rgba(theme().muted)).child(text);
        rows.push(text.into_any_element());
    }
    rows.push(div().flex_shrink_0().h(px(if is_above { 4. } else { 24. })).into_any_element());

    let first = if is_above { rows.len() - 1 } else { 0 };
    match std::mem::replace(&mut launcher.reveal, Reveal::No) {
        Reveal::No => {}
        Reveal::Jump => launcher.scroll.scroll_to_top_of_item(selected_row.saturating_sub(CONTEXT)),
        _ if launcher.selected == 0 => launcher.scroll.scroll_to_item(first),
        reveal if (reveal == Reveal::Down) == is_above => launcher.scroll.scroll_to_item(selected_row - 1),
        _ => launcher.scroll.scroll_to_item(selected_row + 1),
    }
    let list = div().id("results").h_full().overflow_y_scroll().track_scroll(&launcher.scroll);
    list.flex().flex_col().px_2().children(rows)
}

fn title(section: &'static str, is_first: bool) -> Div {
    let title = div().flex_shrink_0().px(px(10.)).pt(px(if is_first { 4. } else { 12. })).pb(px(4.));
    title.text_xs().font_weight(FontWeight::MEDIUM).text_color(rgba(theme().muted)).child(section)
}

fn row(launcher: &Launcher, index: usize, item: &Item, is_narrow: bool, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let is_selected = index == launcher.selected;
    let theme = if is_selected { theme().on_selection() } else { theme() };
    let subtitle = div().flex_shrink_0().max_w(px(260.)).truncate().text_xs().text_color(rgba(theme.faint));
    let name = div()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .flex()
        .items_center()
        .gap_2()
        .child(div().min_w_0().truncate().child(item.name.clone()))
        .when(!is_narrow, |name| name.child(subtitle.child(item.subtitle.clone())));
    let name = if item.trailing == Trailing::Value { with_value(item, theme, cx) } else { name };
    let name = if item.explanation.is_empty() { name } else { explained(name, item.explanation, theme) };
    div()
        .id(index)
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .min_h(px(38.))
        .px(px(10.))
        .when(!item.explanation.is_empty(), |row| row.py(px(8.)))
        .rounded(px(10.))
        .text_sm()
        .text_color(rgba(theme.text))
        .when(is_selected, |row| row.bg(rgba(theme.selected)))
        .when(!is_selected, |row| row.hover(|row| row.bg(rgba(theme.hover))))
        .on_click(cx.listener(move |launcher, _, window, cx| open(launcher, index, window, cx)))
        .child(launcher.icons.show(item, 26.))
        .child(name)
        .when(!is_narrow, |row| row.child(trailing(launcher, item, theme)))
}

fn open(launcher: &mut Launcher, index: usize, window: &mut Window, cx: &mut Context<Launcher>) {
    launcher.menu = None;
    launcher.selected = index;
    launcher.submit(window, cx);
}

fn with_value(item: &Item, theme: Theme, cx: &App) -> Div {
    let value = div().flex_1().min_w_0().truncate().text_xs().text_color(rgba(theme.muted));
    let value = value.font_family(cx.theme().mono_font_family.clone()).child(item.description.replace('\n', " "));
    let name = div().w(px(VALUE_NAME)).flex_shrink_0().truncate().child(item.name.clone());
    div().flex_1().min_w_0().flex().items_center().gap_2().child(name).child(value)
}

fn trailing(launcher: &Launcher, item: &Item, theme: Theme) -> Div {
    let end = div().flex().flex_shrink_0().items_center().gap_1().text_xs().text_color(rgba(theme.muted));
    let field =
        |color: u32| div().h(px(22.)).px_2().flex().items_center().rounded(px(6.)).border_1().border_color(rgba(color));
    match item.trailing {
        Trailing::Value => end,
        Trailing::Text => end.child(item.description.clone()),
        Trailing::Switch(on) => end.child(switch(on)),
        Trailing::Open => end.child(item.description.clone()).child(symbol("chevron-right").size(px(14.))),
        Trailing::Choice => end.child(item.description.clone()).child(symbol("chevrons-up-down").size(px(12.))),
        Trailing::Keys if launcher.is_capturing(&item.name) => {
            end.child(field(theme.accent).text_color(rgba(theme.text)).child("Press keys..."))
        }
        Trailing::Keys if item.description.is_empty() => {
            end.child(field(theme.line).text_color(rgba(theme.faint)).child("Record Hotkey"))
        }
        Trailing::Keys => end.children(keys(&item.description, theme)),
        Trailing::Label => {
            let shortcut = item.shortcut.iter().map(|name| key(*name, theme));
            end.children(hotkey(launcher, item, theme))
                .children(shortcut)
                .child(div().ml_1().child(item.kind.info().label))
        }
    }
}

fn hotkey(launcher: &Launcher, item: &Item, theme: Theme) -> Vec<Div> {
    let hotkeys = launcher.services.hotkeys.borrow();
    let set = hotkeys.of(&item.name).filter(|_| item.can_have_hotkey);
    set.map(|set| keys(&pretty_keys(set), theme)).unwrap_or_default()
}

fn keys(text: &str, theme: Theme) -> Vec<Div> {
    text.split(" + ").map(|name| key(name.to_string(), theme)).collect()
}

fn card(launcher: &Launcher, index: usize, item: &Item, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let side = |text: &str, label: &'static str| {
        let label = div()
            .px_2()
            .rounded(px(5.))
            .bg(rgba(theme().selected))
            .text_xs()
            .text_color(rgba(theme().on_selection().muted))
            .child(label);
        let text = div().max_w_full().truncate().text_xl().font_weight(FontWeight::SEMIBOLD).child(text.to_string());
        div().flex_1().min_w_0().flex().flex_col().items_center().gap_2().child(text).child(label)
    };
    let color = if index == launcher.selected { theme().tone(CARD_SELECTED) } else { theme().cell };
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
        .child(symbol("arrow-right").size(px(16.)).text_color(rgba(theme().faint)))
        .child(side(&item.description, "Answer"))
}
