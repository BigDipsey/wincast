use gpui_kit::*;

use super::Reveal;
use crate::core::{Launcher, Layout};

impl Launcher {
    pub fn select(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.question.is_some() {
            return;
        }
        self.notice = None;
        if let Some(entry) = self.menu {
            self.menu = Some(next(entry, self.actions().len(), down));
            return cx.notify();
        }
        if self.screen.is_some() {
            return;
        }
        if self.page.layout() == Layout::Grid {
            self.selected = self.grid.step(self.selected, down);
            self.grid.reveal(self.selected);
            return cx.notify();
        }
        let old = self.selected;
        self.selected = next(old, self.results.len(), down);
        self.reveal = if self.selected > old { Reveal::Down } else { Reveal::Up };
        cx.notify();
    }

    pub fn select_side(&mut self, right: bool, cx: &mut Context<Self>) {
        let last = self.results.len().saturating_sub(1);
        self.selected = if right { (self.selected + 1).min(last) } else { self.selected.saturating_sub(1) };
        self.grid.reveal(self.selected);
        cx.notify();
    }

    pub fn can_select_side(&self) -> bool {
        self.screen.is_none() && self.menu.is_none() && self.page.layout() == Layout::Grid
    }
}

fn next(at: usize, count: usize, down: bool) -> usize {
    let count = count.max(1);
    if down { (at + 1) % count } else { (at + count - 1) % count }
}

#[cfg(test)]
mod tests {
    use super::next;

    #[test]
    fn goes_around() {
        assert_eq!([next(0, 3, true), next(2, 3, true)], [1, 0]);
        assert_eq!([next(1, 3, false), next(0, 3, false)], [0, 2]);
        assert_eq!(next(0, 0, true), 0);
    }
}
