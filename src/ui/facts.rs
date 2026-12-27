use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Fact, Launcher};
use crate::ui::theme::theme;

pub fn facts(facts: Vec<Fact>, cx: &mut Context<Launcher>) -> Div {
    let facts: Vec<_> = facts.into_iter().map(|it| fact(it, cx)).collect();
    div().flex().flex_shrink_0().gap_1().px_2().pb_1().children(facts)
}

fn fact(fact: Fact, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let is_chosen = fact.is_chosen == Some(true);
    let theme = if is_chosen { theme().on_selection() } else { theme() };
    let name = fact.name;
    let value = div().w_full().truncate().text_sm().font_weight(FontWeight::MEDIUM).child(fact.value);
    div()
        .id(name)
        .flex_1()
        .min_w_0()
        .px(px(10.))
        .py(px(5.))
        .rounded(px(10.))
        .text_color(rgba(theme.text))
        .when(is_chosen, |fact| fact.bg(rgba(theme.selected)))
        .when(fact.is_chosen.is_some(), |fact| {
            fact.cursor_pointer()
                .on_click(cx.listener(move |launcher, _, _, cx| launcher.page.clone().choose(name, launcher, cx)))
        })
        .child(div().text_xs().text_color(rgba(theme.muted)).child(name))
        .child(value)
}
