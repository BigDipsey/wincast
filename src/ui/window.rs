use gpui_kit::component::input::{Backspace, Escape, IndentInline, MoveDown, MoveUp};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::Launcher;
use crate::ui::theme::*;
use crate::ui::{footer, header, list, menu};

actions!(wincast, [ToggleActions, OpenSettings]);

pub fn key_bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new("ctrl-k", ToggleActions, None), KeyBinding::new("ctrl-,", OpenSettings, None)]
}

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = div().relative().size_full().flex().flex_col().overflow_hidden().rounded(px(CORNER));
        let frame = frame.bg(rgba(BG)).text_color(rgba(TEXT)).border_1().border_color(rgba(LINE));
        with_keys(frame, cx)
            .child(header::header(self, cx))
            .child(body(self, cx).mb(px(48.)))
            .child(footer::fade(WIDTH))
            .child(footer::menu_button(cx))
            .children(footer::status(self))
            .children(footer::bar(self, cx))
            .children(self.menu.map(|highlighted| menu::menu(self, highlighted, cx)))
    }
}

fn body(launcher: &mut Launcher, cx: &mut Context<Launcher>) -> Div {
    let list = list::list(launcher, false, cx);
    div().flex_1().min_h_0().flex().child(list.flex_1().min_w_0())
}

fn with_keys(frame: Div, cx: &mut Context<Launcher>) -> Div {
    frame
        .on_action(cx.listener(|launcher, _: &ToggleActions, _, cx| launcher.toggle_menu(cx)))
        .on_action(
            cx.listener(|launcher, _: &OpenSettings, window, cx| launcher.go_to("Settings", String::new(), window, cx)),
        )
        .capture_action(cx.listener(|launcher, _: &Escape, window, cx| {
            cx.stop_propagation();
            launcher.back(window, cx);
        }))
        .capture_action(cx.listener(|launcher, _: &Backspace, window, cx| {
            if launcher.backspace(window, cx) {
                cx.stop_propagation();
            }
        }))
        .capture_action(cx.listener(|_, _: &IndentInline, _, cx| {
            cx.stop_propagation();
        }))
        .capture_action(cx.listener(|launcher, _: &MoveUp, _, cx| select(launcher, false, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveDown, _, cx| select(launcher, true, cx)))
}

fn select(launcher: &mut Launcher, down: bool, cx: &mut Context<Launcher>) {
    cx.stop_propagation();
    launcher.select(down, cx);
}
