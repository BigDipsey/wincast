use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::rows::{Row, row, value};
use super::tips::{FAVORITES, TIPS};
use super::tutorial::{Tutorial, launcher_hint};
use crate::core::{Launcher, Screen, Services};
use crate::features::look::{OPTIONS, apply, palette_colors};
use crate::ui::color::read_color;
use crate::ui::parts::tile;
use crate::ui::theme::{GREEN, look, theme};

const COLUMNS: usize = 3;

pub const SETUP: [Step; 4] = [Step::Themes, Step::Extras, Step::Lessons, Step::End];
pub const TOUR: [Step; 4] = [Step::Lessons, Step::Tips, Step::Hotkeys, Step::End];

#[derive(Clone, Copy, PartialEq)]
pub enum Step {
    Themes,
    Extras,
    Lessons,
    Tips,
    Hotkeys,
    End,
}

impl Step {
    fn title(self) -> &'static str {
        match self {
            Step::Themes => "Pick a theme",
            Step::Extras => "Turn on what you need",
            Step::Lessons => "Try the keys",
            Step::Tips => "Just type it",
            Step::Hotkeys => "Hotkeys that save time",
            Step::End => "All set",
        }
    }
}

#[derive(Clone)]
pub struct Setup(Rc<State>);

struct State {
    services: Services,
    steps: &'static [Step],
    tutorial: RefCell<Tutorial>,
    step: Cell<usize>,
    selected: Cell<usize>,
    scroll: ScrollHandle,
}

impl Setup {
    pub fn new(steps: &'static [Step], services: Services, window: &mut Window, cx: &mut Context<Launcher>) -> Self {
        let setup = Setup(Rc::new(State {
            tutorial: RefCell::new(Tutorial::new(services.hotkeys.clone())),
            services,
            steps,
            step: Cell::new(0),
            selected: Cell::new(0),
            scroll: ScrollHandle::new(),
        }));
        setup.go_to(0, window, cx);
        setup
    }

    fn step(&self) -> Step {
        self.0.steps[self.0.step.get()]
    }

    fn go_to(&self, step: usize, window: &mut Window, cx: &mut Context<Launcher>) {
        let is_back = step < self.0.step.replace(step);
        let mut tutorial = self.0.tutorial.borrow_mut();
        match self.step() {
            Step::Lessons => tutorial.start(is_back, window, cx),
            _ => *tutorial = Tutorial::new(self.0.services.hotkeys.clone()),
        }
        let current = OPTIONS[0].value(&look());
        let theme = OPTIONS[0].choices.iter().position(|choice| choice.1 == current).unwrap_or(0);
        self.0.selected.set(if self.step() == Step::Themes { theme } else { 0 });
        self.0.scroll.scroll_to_item(0);
    }

    fn rows(&self) -> Vec<Row> {
        match self.step() {
            Step::Tips => TIPS.iter().map(Row::Tip).collect(),
            Step::Hotkeys => FAVORITES.iter().map(Row::Hotkey).collect(),
            Step::Extras => self.0.services.setting_list.borrow().extras().into_iter().map(Row::Setting).collect(),
            _ => Vec::new(),
        }
    }

    fn pick_theme(&self, at: usize, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some((_, name)) = OPTIONS[0].choices.get(at) else { return };
        self.0.selected.set(at);
        let result = apply(&OPTIONS[0], name, launcher, window, cx);
        show_problem(result, launcher, cx);
    }

    fn change(&self, at: usize, is_forward: bool, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
        self.0.selected.set(at);
        if let Some(row) = self.rows().get(at) {
            let result = row.change(is_forward, launcher, cx);
            show_problem(result, launcher, cx);
        }
    }

    fn select(&self, down: bool, cx: &mut Context<Launcher>) {
        let count = self.rows().len().max(1);
        let old = self.0.selected.get();
        let selected = (old + if down { 1 } else { count - 1 }) % count;
        self.0.selected.set(selected);
        let row = selected + usize::from(theme().is_above);
        self.0.scroll.scroll_to_item(if selected > old { (row + 1).min(count) } else { row.saturating_sub(1) });
        cx.notify();
    }

    fn themes(&self, cx: &mut Context<Launcher>) -> Div {
        let choices = OPTIONS[0].choices;
        let lines = (0..choices.len()).step_by(COLUMNS).map(|start| {
            let cards = (start..(start + COLUMNS).min(choices.len())).map(|at| self.theme_card(at, choices[at].1, cx));
            div().flex().gap_3().flex_1().min_h_0().children(cards.collect::<Vec<_>>())
        });
        div().size_full().flex().flex_col().gap_3().px_5().pt_1().pb(px(26.)).children(lines.collect::<Vec<_>>())
    }

    fn theme_card(&self, at: usize, name: &'static str, cx: &mut Context<Launcher>) -> Stateful<Div> {
        let is_selected = at == self.0.selected.get();
        let [background, text, accent, selection, _] =
            palette_colors(name).unwrap_or_default().map(|color| read_color(color).unwrap_or_default());
        let line = |width: f32, color: u32| div().w(relative(width)).h(px(5.)).rounded_full().bg(rgba(color));
        let picked = div().p(px(5.)).rounded(px(5.)).bg(rgba(selection)).child(line(0.5, text));
        let setup = self.clone();
        div()
            .id(("theme", at))
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .justify_between()
            .p_3()
            .rounded(px(12.))
            .bg(rgba(background))
            .text_color(rgba(text))
            .border_2()
            .border_color(rgba(if is_selected { theme().accent } else { theme().line }))
            .hover(|card| card.opacity(0.9))
            .child(div().flex().flex_col().gap(px(6.)).child(line(0.35, accent)).child(picked).child(line(0.7, text)))
            .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(name))
            .on_click(cx.listener(move |launcher, _, window, cx| setup.pick_theme(at, launcher, window, cx)))
    }

    fn list(&self, cx: &mut Context<Launcher>) -> Div {
        let mut rows: Vec<_> =
            self.rows().iter().enumerate().map(|(at, row)| self.line(at, row, cx).into_any_element()).collect();
        let space = if theme().is_above { 0 } else { rows.len() };
        rows.insert(space, div().flex_shrink_0().h_6().into_any_element());
        let list = div().id("setup").size_full().overflow_y_scroll().track_scroll(&self.0.scroll);
        div().size_full().child(list.flex().flex_col().px_3().children(rows))
    }

    fn line(&self, at: usize, item: &Row, cx: &mut Context<Launcher>) -> Stateful<Div> {
        let services = &self.0.services;
        let is_selected = at == self.0.selected.get();
        let theme = if is_selected { theme().on_selection() } else { theme() };
        let line =
            row(item.icon(services), item.name(), item.explanation(services), is_selected, theme).id(("row", at));
        let line = line.child(value(item.value(services), theme));
        let setup = self.clone();
        line.on_click(cx.listener(move |launcher, _, _, cx| setup.change(at, true, launcher, cx)))
    }

    fn end(&self) -> Div {
        let hint = launcher_hint(&self.0.services.hotkeys.borrow());
        let quiet = |text: String| div().text_sm().text_color(rgba(theme().muted)).child(text);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .child(tile(("check", GREEN), 56.))
            .child(div().text_lg().font_weight(FontWeight::SEMIBOLD).child("WinCast is ready"))
            .child(quiet(hint))
            .child(quiet("You can change everything later in the settings with Ctrl + ,".to_string()))
            .child(quiet("Type help to see the keys again.".to_string()))
    }
}

fn show_problem(result: Result<(), String>, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
    launcher.notice = result.err();
    cx.notify();
}

fn theme_beside(at: usize, key: &str, count: usize) -> Option<usize> {
    let next = match key {
        "left" => at.checked_sub(1)?,
        "right" => at + 1,
        "up" => at.checked_sub(COLUMNS)?,
        "down" => at + COLUMNS,
        _ => return None,
    };
    (next < count).then_some(next)
}

impl Screen for Setup {
    fn title(&self) -> String {
        let step = self.0.step.get();
        format!("{}  \u{b7}  {} of {}", self.step().title(), step + 1, self.0.steps.len())
    }

    fn primary(&self) -> &'static str {
        match self.step() {
            Step::Lessons => "Skip",
            Step::End => "Start",
            _ => "Continue",
        }
    }

    fn submit(&self, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        launcher.notice = None;
        let has_more = self.step() == Step::Lessons && !self.0.tutorial.borrow().is_over();
        match self.step() {
            Step::Lessons if has_more && self.0.tutorial.borrow().next() => {}
            Step::End => launcher.go_to_start(window, cx),
            _ => self.go_to(self.0.step.get() + 1, window, cx),
        }
        cx.notify();
    }

    fn key(
        &self,
        stroke: &Keystroke,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) -> bool {
        let (step, at, key) = (self.step(), self.0.selected.get(), stroke.key.as_str());
        if step == Step::Lessons {
            let is_right = self.0.tutorial.borrow().press(stroke);
            cx.notify();
            if is_right || !matches!(key, "enter" | "escape") {
                return true;
            }
        }
        match key {
            "enter" => self.submit(launcher, window, cx),
            "escape" => launcher.leave_screen(window, cx),
            "left" | "right" | "up" | "down" if step == Step::Themes => {
                if let Some(next) = theme_beside(at, key, OPTIONS[0].choices.len()) {
                    self.pick_theme(next, launcher, window, cx);
                }
            }
            "up" | "down" => self.select(key == "down", cx),
            "left" | "right" | "space" => self.change(at, key != "left", launcher, cx),
            _ => return false,
        }
        true
    }

    fn hotkey(&self, cx: &mut Context<Launcher>) -> bool {
        cx.notify();
        self.step() == Step::Lessons && self.0.tutorial.borrow().press_launcher()
    }

    fn back(&self, window: &mut Window, cx: &mut Context<Launcher>) -> bool {
        if self.step() == Step::Lessons && self.0.tutorial.borrow().back() {
            return true;
        }
        let step = self.0.step.get();
        if step > 0 {
            self.go_to(step - 1, window, cx);
        }
        step > 0
    }

    fn is_kept(&self) -> bool {
        true
    }

    fn render(&self, cx: &mut Context<Launcher>) -> Div {
        let view = div().flex_1().min_h_0();
        match self.step() {
            Step::Themes => view.child(self.themes(cx)),
            Step::Lessons => view.child(self.0.tutorial.borrow().render()),
            Step::End => view.child(self.end()),
            _ => view.child(self.list(cx)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::theme_beside;

    #[test]
    fn moves_between_the_themes() {
        assert_eq!(theme_beside(0, "right", 6), Some(1));
        assert_eq!(theme_beside(1, "down", 6), Some(4));
        assert_eq!(theme_beside(4, "up", 6), Some(1));
        assert_eq!([theme_beside(0, "left", 6), theme_beside(4, "down", 6), theme_beside(5, "right", 6)], [None; 3]);
    }
}
