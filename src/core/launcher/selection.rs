use gpui_kit::*;

use super::Reveal;
use crate::core::Launcher;

impl Launcher {
    pub fn select(&mut self, down: bool, cx: &mut Context<Self>) {
        self.notice = None;
        if let Some(entry) = self.menu {
            self.menu = Some(next(entry, self.actions().len(), down));
            return cx.notify();
        }
        self.selected = next(self.selected, self.results.len(), down);
        self.reveal = if down && self.selected > 0 { Reveal::Down } else { Reveal::Up };
        cx.notify();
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
