use std::ops::Range;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::{Item, Launcher};
use crate::ui::theme::*;

const BORDER: u32 = 0xeb;
const BORDER_HOVER: u32 = 0x6b;
const EMOJI_FONT: &str = if cfg!(windows) { "Segoe UI Emoji" } else { "Noto Color Emoji" };

pub fn columns() -> usize {
    ((theme().width - 24.) / 90.) as usize
}

enum Line {
    Title(&'static str, usize),
    Cells(Range<usize>),
}

pub struct Grid {
    lines: Vec<Line>,
    list: ListState,
}

impl Grid {
    pub fn new() -> Self {
        Grid { lines: Vec::new(), list: ListState::new(0, ListAlignment::Top, px(200.)) }
    }

    pub fn fill(&mut self, items: &[Item]) {
        self.lines.clear();
        let mut start = 0;
        for section in items.chunk_by(|a, b| a.section == b.section) {
            self.lines.push(Line::Title(section[0].section, section.len()));
            let end = start + section.len();
            while start < end {
                let next = (start + columns()).min(end);
                self.lines.push(Line::Cells(start..next));
                start = next;
            }
        }
        self.list.reset(self.lines.len());
    }

    pub fn step(&self, selected: usize, down: bool) -> usize {
        let Some(at) = self.line_of(selected) else { return 0 };
        let Line::Cells(current) = &self.lines[at] else { return selected };
        let column = selected - current.start;
        let cell = |line: &Line| match line {
            Line::Cells(cells) => Some((cells.start + column).min(cells.end - 1)),
            Line::Title(..) => None,
        };
        let next = if down {
            self.lines[at + 1..].iter().find_map(cell)
        } else {
            self.lines[..at].iter().rev().find_map(cell)
        };
        next.unwrap_or(selected)
    }

    pub fn reveal(&self, selected: usize) {
        if let Some(line) = self.line_of(selected) {
            let (line, next) = if line == 1 { (0, 0) } else { (line, (line + 1).min(self.lines.len() - 1)) };
            self.list.scroll_to_reveal_item(next);
            self.list.scroll_to_reveal_item(line);
        }
    }

    fn line_of(&self, selected: usize) -> Option<usize> {
        self.lines.iter().position(|line| matches!(line, Line::Cells(cells) if cells.contains(&selected)))
    }
}

pub fn grid(launcher: &Launcher, cx: &mut Context<Launcher>) -> Div {
    let lines = list(launcher.grid.list.clone(), cx.processor(|launcher, at: usize, _, cx| line(launcher, at, cx)));
    div().flex_1().min_h_0().child(lines.size_full())
}

fn line(launcher: &Launcher, at: usize, cx: &mut Context<Launcher>) -> AnyElement {
    match launcher.grid.lines.get(at) {
        Some(Line::Title(title, count)) => div()
            .flex()
            .gap(px(6.))
            .px(px(16.))
            .pt(px(if at == 0 { 4. } else { 14. }))
            .pb(px(8.))
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgba(theme().muted))
            .child(*title)
            .child(div().text_color(rgba(theme().faint)).child(count.to_string()))
            .into_any_element(),
        Some(Line::Cells(cells)) => {
            let cells: Vec<_> = cells.clone().map(|index| cell(launcher, index, cx)).collect();
            div().flex().gap(px(8.)).px(px(16.)).pb(px(8.)).children(cells).into_any_element()
        }
        None => div().into_any_element(),
    }
}

fn cell(launcher: &Launcher, index: usize, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let is_selected = index == launcher.selected;
    let name = launcher.results.get(index).map(|item| item.name.clone()).unwrap_or_default();
    div()
        .id(("cell", index))
        .flex()
        .items_center()
        .justify_center()
        .size(px(82.))
        .rounded(px(12.))
        .border_2()
        .border_color(rgba(if is_selected { theme().tone(BORDER) } else { 0 }))
        .bg(rgba(if is_selected { theme().selected } else { theme().cell }))
        .text_color(rgba(if is_selected { theme().on_selection().text } else { theme().text }))
        .when(!is_selected, |cell| cell.hover(|cell| cell.border_color(rgba(theme().tone(BORDER_HOVER)))))
        .font_family(EMOJI_FONT)
        .text_size(px(38.))
        .child(name)
        .on_click(cx.listener(move |launcher, event: &ClickEvent, window, cx| {
            launcher.menu = None;
            launcher.selected = index;
            if event.click_count() > 1 {
                launcher.submit(window, cx);
            }
            cx.notify();
        }))
}
