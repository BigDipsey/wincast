#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    To(usize),
    Up,
    Down,
}

impl Level {
    pub const STEP: usize = 10;

    pub fn after(self, current: usize) -> usize {
        match self {
            Level::To(percent) => percent.min(100),
            Level::Up => (current + Level::STEP).min(100),
            Level::Down => current.saturating_sub(Level::STEP),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Level;

    #[test]
    fn stays_between_nothing_and_everything() {
        assert_eq!(Level::To(37).after(80), 37);
        assert_eq!(Level::Up.after(95), 100);
        assert_eq!(Level::Down.after(4), 0);
    }
}
