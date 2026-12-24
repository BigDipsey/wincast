use gpui_kit::component::input::{Backspace, Escape, IndentInline, MoveDown, MoveLeft, MoveRight, MoveUp};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Layout};
use crate::ui::theme::*;
use crate::ui::{footer, grid, header, list, menu, preview, question};

const LIST_WIDTH: f32 = 290.;

actions!(wincast, [ToggleActions, OpenSettings]);

pub fn key_bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new("ctrl-k", ToggleActions, None), KeyBinding::new("ctrl-,", OpenSettings, None)]
}

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (body, list_width) = body(self, cx);
        let frame = div().relative().size_full().flex().flex_col().overflow_hidden().rounded(px(CORNER));
        let frame = frame.bg(rgba(BG)).text_color(rgba(TEXT)).border_1().border_color(rgba(LINE));
        with_keys(frame, cx)
            .child(header::header(self, cx))
            .child(body.mb(px(48.)))
            .child(footer::fade(list_width))
            .child(footer::menu_button(cx))
            .children(footer::status(self))
            .children(footer::bar(self, cx))
            .children(self.menu.map(|highlighted| menu::menu(self, highlighted, cx)))
            .children(self.question.as_ref().map(|question| question::question(self, question, cx)))
    }
}

fn body(launcher: &mut Launcher, cx: &mut Context<Launcher>) -> (Div, f32) {
    if let Some(screen) = launcher.screen.clone() {
        return (screen.render(cx), WIDTH);
    }
    if launcher.page.layout() == Layout::Grid && !launcher.results.is_empty() {
        return (grid::grid(launcher, cx), WIDTH);
    }
    let page = launcher.page.clone();
    let preview = launcher.current().and_then(|item| page.preview(item, cx)).map(preview::preview);
    let list = list::list(launcher, preview.is_some(), cx);
    let body = div().flex_1().min_h_0().flex();
    match preview {
        Some(preview) => (body.child(list.w(px(LIST_WIDTH)).flex_shrink_0()).child(preview), LIST_WIDTH),
        None => (body.child(list.flex_1().min_w_0()), WIDTH),
    }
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
        .capture_action(cx.listener(|launcher, _: &IndentInline, window, cx| {
            cx.stop_propagation();
            if let Some(command) = launcher.tab_command().filter(|_| launcher.screen.is_none()) {
                command.run(launcher.query(cx), launcher, window, cx);
            }
        }))
        .capture_action(cx.listener(|launcher, _: &MoveUp, _, cx| select(launcher, false, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveDown, _, cx| select(launcher, true, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveLeft, _, cx| select_side(launcher, false, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveRight, _, cx| select_side(launcher, true, cx)))
}

fn select(launcher: &mut Launcher, down: bool, cx: &mut Context<Launcher>) {
    if launcher.has_field() {
        cx.stop_propagation();
        launcher.select(down, cx);
    }
}

fn select_side(launcher: &mut Launcher, right: bool, cx: &mut Context<Launcher>) {
    if launcher.can_select_side() {
        cx.stop_propagation();
        launcher.select_side(right, cx);
    }
}
