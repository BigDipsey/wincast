use gpui_kit::component::input::{Backspace, Escape, IndentInline, MoveDown, MoveLeft, MoveRight, MoveUp};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Launcher, Layout, Menu};
use crate::ui::theme::*;
use crate::ui::{facts, footer, grid, header, list, menu, preview, question};

const BAR: f32 = 48.;
const HEADER: f32 = 56.;
const SLIM: f32 = 46.;
const LIST_WIDTH: f32 = 290.;

actions!(wincast, [ToggleActions, OpenSettings]);

pub fn key_bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new("ctrl-k", ToggleActions, None), KeyBinding::new("ctrl-,", OpenSettings, None)]
}

impl Render for Launcher {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.is_slim(cx) {
            return slim_bar(self, cx);
        }
        let (body, list_width) = body(self, cx);
        let frame = div().relative().size_full().flex().overflow_hidden().rounded(px(theme().corner));
        let frame = frame
            .bg(rgba(theme().background))
            .text_color(rgba(theme().text))
            .border(px(theme().border))
            .border_color(rgba(theme().line));
        let (frame, body) = if theme().is_above {
            (frame.flex_col_reverse(), body.mt(px(BAR)))
        } else {
            (frame.flex_col(), body.mb(px(BAR)))
        };
        with_keys(frame, cx)
            .child(header::header(self, cx))
            .child(body)
            .child(footer::fade(list_width))
            .children(self.screen.is_none().then(|| footer::menu_button(cx)))
            .children(footer::status(self))
            .children(footer::start_hint(self, cx))
            .children(footer::bar(self, cx))
            .children(self.menu.map(|highlighted| menu::menu(self, highlighted, cx)))
            .children(self.question.as_ref().map(|question| question::question(self, question, cx)))
            .into_any_element()
    }
}

impl Launcher {
    fn is_slim(&self, cx: &App) -> bool {
        let has_popup = self.menu.is_some() || self.question.is_some() || self.notice.is_some();
        self.is_at_start() && self.results.is_empty() && self.query(cx).is_empty() && !has_popup
    }
}

fn slim_bar(launcher: &Launcher, cx: &mut Context<Launcher>) -> AnyElement {
    let bar = div()
        .id("slim")
        .w_full()
        .h(px(SLIM))
        .overflow_hidden()
        .flex()
        .items_center()
        .pr(px(SLIM / 3.))
        .rounded(px(theme().corner.min(SLIM / 2.)))
        .bg(rgba(theme().background))
        .text_color(rgba(theme().text))
        .border(px(theme().border))
        .border_color(rgba(theme().line))
        .occlude()
        .child(header::header(launcher, cx).flex_1().min_w_0())
        .child(footer::settings_hint(cx));
    let space = div().id("space").size_full().flex().flex_col().py(px((HEADER - SLIM) / 2.));
    let space = space.when(theme().is_above, |space| space.justify_end());
    let space = space.on_click(cx.listener(|launcher, _, window, _| launcher.hide(window)));
    with_keys(div().size_full(), cx).child(space.child(bar)).into_any_element()
}

fn body(launcher: &mut Launcher, cx: &mut Context<Launcher>) -> (Div, f32) {
    if let Some(screen) = launcher.screen.clone() {
        return (screen.render(cx), theme().width);
    }
    if launcher.page.layout() == Layout::Grid && !launcher.results.is_empty() {
        return (grid::grid(launcher, cx), theme().width);
    }
    let page = launcher.page.clone();
    let preview = launcher.current().and_then(|item| page.preview(item, cx)).map(preview::preview);
    let list = list::list(launcher, preview.is_some(), cx);
    let body = div().flex_1().min_h_0().flex();
    let known = page.facts();
    if !known.is_empty() {
        let list = div().flex_1().min_h_0().child(list);
        let column = body.flex_col().when(theme().is_above, |column| column.flex_col_reverse());
        return (column.child(facts::facts(known, cx)).child(list), theme().width);
    }
    match preview {
        Some(preview) => (body.child(list.w(px(LIST_WIDTH)).flex_shrink_0()).child(preview), LIST_WIDTH),
        None => (body.child(list.flex_1().min_w_0()), theme().width),
    }
}

fn with_keys(frame: Div, cx: &mut Context<Launcher>) -> Div {
    frame
        .on_action(cx.listener(|launcher, _: &ToggleActions, _, cx| launcher.toggle_menu(Menu::Item, cx)))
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
        .capture_action(cx.listener(|_, _: &IndentInline, _, cx| cx.stop_propagation()))
        .capture_action(cx.listener(|launcher, _: &MoveUp, _, cx| select(launcher, false, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveDown, _, cx| select(launcher, true, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveLeft, _, cx| select_side(launcher, false, cx)))
        .capture_action(cx.listener(|launcher, _: &MoveRight, _, cx| select_side(launcher, true, cx)))
}

fn select(launcher: &mut Launcher, down: bool, cx: &mut Context<Launcher>) {
    if launcher.screen.is_none() {
        cx.stop_propagation();
        let is_list = launcher.menu.is_none() && launcher.screen.is_none() && launcher.page.layout() == Layout::List;
        launcher.select(down != (is_list && theme().is_above), cx);
    }
}

fn select_side(launcher: &mut Launcher, right: bool, cx: &mut Context<Launcher>) {
    if launcher.can_select_side() {
        cx.stop_propagation();
        launcher.select_side(right, cx);
    }
}
