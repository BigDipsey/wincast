#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Placement {
    Part { left: f64, top: f64, right: f64, bottom: f64 },
    FullHeight,
    FullWidth,
    ReasonableSize,
    Center,
    Resize(f64),
}

pub fn place(placement: Placement, area: Rect, now: Rect) -> Rect {
    match placement {
        Placement::Part { left, top, right, bottom } => part(area, left, top, right, bottom),
        Placement::FullHeight => Rect { y: area.y, h: area.h, ..now },
        Placement::FullWidth => Rect { x: area.x, w: area.w, ..now },
        Placement::ReasonableSize => centered(area, (area.w * 6 / 10).min(1025), (area.h * 6 / 10).min(900)),
        Placement::Center => centered(area, now.w, now.h),
        Placement::Resize(step) => resized(area, now, step),
    }
}

pub fn place_on_other_screen(now: Rect, from: Rect, to: Rect) -> Rect {
    let (w, h) = (now.w.min(to.w), now.h.min(to.h));
    let x = to.x + ((now.x - from.x) as f64 * to.w as f64 / from.w.max(1) as f64) as i32;
    let y = to.y + ((now.y - from.y) as f64 * to.h as f64 / from.h.max(1) as f64) as i32;
    Rect { x: x.clamp(to.x, to.x + to.w - w), y: y.clamp(to.y, to.y + to.h - h), w, h }
}

fn part(area: Rect, left: f64, top: f64, right: f64, bottom: f64) -> Rect {
    let x = |at: f64| area.x + (area.w as f64 * at).round() as i32;
    let y = |at: f64| area.y + (area.h as f64 * at).round() as i32;
    Rect { x: x(left), y: y(top), w: x(right) - x(left), h: y(bottom) - y(top) }
}

fn centered(area: Rect, w: i32, h: i32) -> Rect {
    let (w, h) = (w.min(area.w), h.min(area.h));
    Rect { x: area.x + (area.w - w) / 2, y: area.y + (area.h - h) / 2, w, h }
}

fn resized(area: Rect, now: Rect, step: f64) -> Rect {
    let w = (now.w + (area.w as f64 * step) as i32).clamp(area.w * 15 / 100, area.w);
    let h = (now.h + (area.h as f64 * step) as i32).clamp(area.h * 15 / 100, area.h);
    let x = (now.x + (now.w - w) / 2).clamp(area.x, area.x + area.w - w);
    let y = (now.y + (now.h - h) / 2).clamp(area.y, area.y + area.h - h);
    Rect { x, y, w, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect { x: 100, y: 0, w: 1921, h: 1040 };
    const NOW: Rect = Rect { x: 300, y: 200, w: 800, h: 600 };

    fn columns(left: f64, right: f64) -> Rect {
        place(Placement::Part { left, top: 0., right, bottom: 1. }, AREA, NOW)
    }

    #[test]
    fn parts_leave_no_gap() {
        let (left, right) = (columns(0., 0.5), columns(0.5, 1.));
        assert_eq!(left.w + right.w, AREA.w);
        assert_eq!(left.x + left.w, right.x);
        assert_eq!(columns(0., 1. / 3.).w + columns(1. / 3., 1.).w, AREA.w);
    }

    #[test]
    fn windows_stay_on_the_screen() {
        let grown = (0..50).fold(NOW, |now, _| place(Placement::Resize(0.05), AREA, now));
        assert_eq!(grown, AREA);
        let other = Rect { x: 2021, y: 0, w: 1280, h: 700 };
        assert_eq!(place_on_other_screen(AREA, AREA, other), other);
    }
}
