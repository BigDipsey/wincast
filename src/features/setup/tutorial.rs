use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::keys::keys;
use super::lessons::{LESSONS, Lesson, Progress, View};
use crate::core::{Launcher, Shared};
use crate::platform::{Hotkeys, LAUNCHER, pretty_keys};
use crate::ui::parts::{key, symbol, tile};
use crate::ui::theme::{GREEN, theme};

const TICK: Duration = Duration::from_millis(40);
const SLOW_TICK: Duration = Duration::from_millis(400);
const FLASH: usize = 8;
const CHEER: usize = 28;
const LEAST_HEIGHT: f32 = 400.;
const MOST_WIDTH: f32 = 640.;
const DEMO_HEIGHT: f32 = 118.;

#[derive(Default)]
struct State {
    lesson: Cell<usize>,
    progress: Cell<Progress>,
    modifiers: Cell<Modifiers>,
    pressed: RefCell<String>,
    flash: Cell<usize>,
    cheer: Cell<usize>,
    is_over: Cell<bool>,
}

pub struct Tutorial {
    state: Rc<State>,
    hotkeys: Shared<Hotkeys>,
}

impl Tutorial {
    pub fn new(hotkeys: Shared<Hotkeys>) -> Self {
        Tutorial { state: Rc::default(), hotkeys }
    }

    pub fn start(&mut self, at_end: bool, window: &mut Window, cx: &mut Context<Launcher>) {
        self.state = Rc::default();
        self.go_to(if at_end { LESSONS.len() - 1 } else { self.first() });
        watch(Rc::downgrade(&self.state), window, cx);
    }

    fn first(&self) -> usize {
        usize::from(self.launcher_keys().is_empty())
    }

    fn go_to(&self, lesson: usize) {
        self.state.lesson.set(lesson);
        self.state.progress.take();
        self.state.cheer.set(0);
    }

    fn lesson(&self) -> &'static Lesson {
        &LESSONS[self.state.lesson.get()]
    }

    fn launcher_keys(&self) -> Vec<String> {
        let keys = self.hotkeys.borrow().of(LAUNCHER).unwrap_or_default().to_string();
        keys.split('+').filter(|key| !key.is_empty()).map(|key| key.trim().to_lowercase()).collect()
    }

    pub fn next(&self) -> bool {
        self.state.next()
    }

    pub fn back(&self) -> bool {
        let lesson = self.state.lesson.get();
        if lesson > self.first() {
            self.go_to(lesson - 1);
        }
        lesson > self.first()
    }

    pub fn is_over(&self) -> bool {
        self.state.is_over.get()
    }

    pub fn press(&self, stroke: &Keystroke) -> bool {
        self.state.light(&stroke.key);
        let next = self.lesson().next(self.state.progress.get(), stroke);
        if let Some(next) = next {
            self.advance(next);
        }
        next.is_some()
    }

    pub fn press_launcher(&self) -> bool {
        let is_wanted = self.state.lesson.get() == 0 && self.state.progress.get().press == 0;
        if is_wanted {
            self.state.light(self.launcher_keys().last().map_or("", String::as_str));
            self.advance(Progress { press: 1, letters: 0 });
        }
        is_wanted
    }

    fn advance(&self, progress: Progress) {
        self.state.progress.set(progress);
        if self.lesson().is_done(progress) {
            self.state.cheer.set(CHEER);
        }
    }

    pub fn render(&self) -> Div {
        let (lesson, progress) = (self.lesson(), self.state.progress.get());
        let is_done = lesson.is_done(progress);
        let launcher = self.launcher_keys();
        let pressed = self.state.pressed.borrow();
        let mut held = self.state.held();
        held.push(pressed.as_str());
        let is_tall = theme().height >= LEAST_HEIGHT;
        let width = (theme().width - 56.).min(MOST_WIDTH);
        div()
            .size_full()
            .pt(px(if theme().is_above { 24. } else { 4. }))
            .pb(px(if theme().is_above { 10. } else { 58. }))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .child(headline(lesson, is_done))
            .when(is_tall, |column| column.child(demo(lesson, progress, width)))
            .child(keys(&lesson.steps(progress, &launcher), &held).flex_1())
            .child(dots(self.state.lesson.get(), self.first()))
    }
}

impl State {
    fn next(&self) -> bool {
        let lesson = self.lesson.get() + 1;
        self.progress.take();
        self.cheer.set(0);
        if lesson < LESSONS.len() {
            self.lesson.set(lesson);
        }
        lesson < LESSONS.len()
    }

    fn light(&self, key: &str) {
        *self.pressed.borrow_mut() = key.to_string();
        self.flash.set(FLASH);
    }

    fn held(&self) -> Vec<&'static str> {
        let held = self.modifiers.get();
        let keys = [(held.control, "ctrl"), (held.alt, "alt"), (held.shift, "shift"), (held.platform, "super")];
        keys.into_iter().filter(|(is_held, _)| *is_held).map(|(_, name)| name).collect()
    }

    fn tick(&self, modifiers: Modifiers) -> bool {
        let is_new = self.modifiers.replace(modifiers) != modifiers;
        let flash = self.flash.get();
        self.flash.set(flash.saturating_sub(1));
        if flash == 1 {
            self.pressed.borrow_mut().clear();
        }
        let cheer = self.cheer.get();
        self.cheer.set(cheer.saturating_sub(1));
        if cheer == 1 && !self.next() {
            self.is_over.set(true);
        }
        is_new || flash == 1 || cheer == 1
    }
}

fn watch(state: Weak<State>, window: &mut Window, cx: &mut Context<Launcher>) {
    cx.spawn_in(window, async move |launcher, cx| {
        let mut pause = TICK;
        loop {
            cx.background_executor().timer(pause).await;
            let Some(state) = state.upgrade().filter(|state| !state.is_over.get()) else { return };
            let is_active = launcher.update_in(cx, |launcher, window, cx| {
                if state.tick(window.modifiers()) {
                    if state.is_over.get() {
                        launcher.submit(window, cx);
                    }
                    cx.notify();
                }
                window.is_window_active()
            });
            let Ok(is_active) = is_active else { return };
            pause = if is_active { TICK } else { SLOW_TICK };
        }
    })
    .detach();
}

fn headline(lesson: &Lesson, is_done: bool) -> Div {
    let check = symbol("check").size(px(18.)).text_color(rgba(theme().readable(GREEN)));
    let title = div().flex().items_center().gap_2().text_lg().font_weight(FontWeight::SEMIBOLD);
    let title = title.when(is_done, |title| title.child(check)).child(lesson.title);
    let hint = div().max_w_full().truncate().text_sm().text_color(rgba(theme().muted)).child(lesson.hint);
    div().w_full().px_5().flex().flex_col().items_center().gap(px(2.)).child(title).child(hint)
}

fn demo(lesson: &'static Lesson, progress: Progress, width: f32) -> Div {
    let is_done = lesson.is_done(progress);
    let is_found = !lesson.typed(progress).is_empty();
    let view = if is_done || is_found { Some(&lesson.after) } else { lesson.before.as_ref() };
    let screen = div().w(px(width)).h(px(DEMO_HEIGHT)).flex_shrink_0().rounded(px(12.)).border_1();
    let Some(view) = view else {
        let text = div().text_sm().text_color(rgba(theme().faint)).child("WinCast is closed");
        let screen = screen.border_dashed().border_color(rgba(theme().tone(0x33)));
        return screen.flex().items_center().justify_center().child(text);
    };
    let text = if is_found { lesson.typed(progress) } else { view.text };
    let screen = screen.bg(rgba(theme().cell)).border_color(rgba(theme().tone(0x1a))).overflow_hidden();
    screen.flex().flex_col().p(px(6.)).child(search(view, text)).children(rows(view))
}

fn search(view: &View, text: &'static str) -> Div {
    let quiet = div().text_color(rgba(theme().faint));
    let words = match text {
        "" => quiet.child(view.empty),
        text => div().child(text),
    };
    let caret = div().w(px(1.5)).h(px(15.)).bg(rgba(theme().accent));
    let bar = div().flex().flex_shrink_0().items_center().gap_2().h(px(30.)).px_2().text_sm();
    let bar = match view.chip {
        "" => bar.child(symbol("search").size(px(14.)).text_color(rgba(theme().muted))),
        chip => bar.child(key(chip, theme())),
    };
    let line = div().flex().items_center().gap(px(2.));
    bar.child(if text.is_empty() { line.child(caret).child(words) } else { line.child(words).child(caret) })
}

fn rows(view: &View) -> Vec<Div> {
    let rows = view.rows.iter().enumerate().map(|(at, (icon, name, place))| {
        let place = div().text_xs().text_color(rgba(theme().muted)).child(*place);
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_2()
            .h(px(33.))
            .px_2()
            .rounded(px(8.))
            .text_sm()
            .when(at == 0, |row| row.bg(rgba(theme().selected)).text_color(rgba(theme().on_selection().text)))
            .child(tile(*icon, 20.))
            .child(div().flex_1().child(*name))
            .child(place)
    });
    rows.collect()
}

fn dots(lesson: usize, first: usize) -> Div {
    let dots = (first..LESSONS.len()).map(|at| {
        let color = if at == lesson { theme().accent } else { theme().tone(0x2e) };
        div().size(px(6.)).rounded_full().bg(rgba(color))
    });
    div().flex().gap(px(6.)).children(dots.collect::<Vec<_>>())
}

pub fn launcher_hint(hotkeys: &Hotkeys) -> String {
    let keys = hotkeys.of(LAUNCHER).map(pretty_keys).unwrap_or_default();
    if keys.is_empty() { String::new() } else { format!("Press {keys} to open WinCast at any time.") }
}
