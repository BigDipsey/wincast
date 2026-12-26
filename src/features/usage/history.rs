use std::collections::VecDeque;

pub const POINTS: usize = 40;

#[derive(Default)]
pub struct History(VecDeque<f32>);

impl History {
    pub fn add(&mut self, value: f32) {
        if self.0.len() == POINTS {
            self.0.pop_front();
        }
        self.0.push_back(value);
    }

    pub fn heights(&self, least_top: f32) -> Vec<f32> {
        let top = self.0.iter().copied().fold(least_top, f32::max);
        let missing = std::iter::repeat_n(0., POINTS - self.0.len());
        missing.chain(self.0.iter().map(|value| (value / top).clamp(0., 1.))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_to_the_highest_value() {
        let mut history = History::default();
        [50., 200.].into_iter().for_each(|value| history.add(value));
        let heights = history.heights(100.);
        assert_eq!((heights.len(), heights[0], heights[POINTS - 2], heights[POINTS - 1]), (POINTS, 0., 0.25, 1.));
        (0..100).for_each(|_| history.add(1.));
        assert_eq!(history.heights(100.), vec![0.01; POINTS]);
    }
}
