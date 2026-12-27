use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Question};
use crate::ui::color::WHITE;
use crate::ui::theme::*;

const CANCEL: u32 = 0x24;
const CONFIRM: u32 = 0xe5453dff;
const SHADE: u32 = 0x00000070;

pub fn question(launcher: &Launcher, question: &Question, cx: &mut Context<Launcher>) -> Div {
    let cancel = button("cancel", "Cancel", theme().tone(CANCEL))
        .on_click(cx.listener(|launcher, _, window, cx| launcher.back(window, cx)));
    let confirm = button("confirm", question.button, CONFIRM).text_color(rgba(WHITE));
    let confirm = confirm.on_click(cx.listener(|launcher, _, window, cx| launcher.submit(window, cx)));
    let title = div().pt_1().text_base().text_center().font_weight(FontWeight::SEMIBOLD).child(question.title.clone());
    let card = div()
        .w(px(300.))
        .p(px(18.))
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .rounded(px(20.))
        .bg(rgba(theme().pill))
        .border_1()
        .border_color(rgba(theme().line))
        .shadow_lg()
        .text_sm()
        .child(launcher.icons.show(&question.item, 52.))
        .child(title)
        .child(div().text_center().text_color(rgba(theme().muted)).child(question.message.clone()))
        .child(div().w_full().flex().gap_2().pt_2().child(cancel).child(confirm));
    let cover = div().absolute().inset_0().flex().items_center().justify_center().rounded(px(theme().corner));
    cover.bg(rgba(SHADE)).occlude().child(card)
}

fn button(id: &'static str, label: &'static str, color: u32) -> Stateful<Div> {
    let button = div().id(id).flex_1().flex().items_center().justify_center().h(px(32.)).rounded_full();
    button.bg(rgba(color)).hover(|button| button.opacity(0.85)).font_weight(FontWeight::MEDIUM).child(label)
}
