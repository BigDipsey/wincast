use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::ConnectionExt as _;

use super::x11::Desktop;
use crate::platform::window_layout::Rect;

pub fn screen_with_pointer(desktop: &Desktop) -> Option<Rect> {
    let pointer = desktop.server.query_pointer(desktop.root).ok()?.reply().ok()?;
    let (x, y) = (i32::from(pointer.root_x), i32::from(pointer.root_y));
    let screens = screens(desktop);
    let is_inside =
        |screen: &&Rect| x >= screen.x && x < screen.x + screen.w && y >= screen.y && y < screen.y + screen.h;
    screens.iter().find(is_inside).or(screens.first()).copied()
}

pub fn screens(desktop: &Desktop) -> Vec<Rect> {
    let monitors =
        desktop.server.randr_get_monitors(desktop.root, true).ok().and_then(|monitors| monitors.reply().ok());
    let monitors = monitors.map(|reply| reply.monitors).unwrap_or_default();
    let current = desktop.numbers(desktop.root, "_NET_CURRENT_DESKTOP").first().map_or(0, |number| *number as usize);
    let areas = desktop.numbers(desktop.root, "_NET_WORKAREA");
    let area = areas.chunks_exact(4).nth(current).map(|area| rect(area[0], area[1], area[2], area[3]));
    let mut screens: Vec<Rect> = monitors
        .iter()
        .map(|screen| Rect { x: screen.x.into(), y: screen.y.into(), w: screen.width.into(), h: screen.height.into() })
        .map(|screen| area.and_then(|area| overlap(screen, area)).unwrap_or(screen))
        .collect();
    screens.sort_by_key(|screen| (screen.x, screen.y));
    screens
}

fn rect(x: u32, y: u32, w: u32, h: u32) -> Rect {
    Rect { x: x as i32, y: y as i32, w: w as i32, h: h as i32 }
}

fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (w, h) = ((a.x + a.w).min(b.x + b.w) - x, (a.y + a.h).min(b.y + b.h) - y);
    (w > 0 && h > 0).then_some(Rect { x, y, w, h })
}

#[cfg(test)]
mod tests {
    use super::{overlap, rect};

    #[test]
    fn leaves_out_the_panel() {
        let (screen, area) = (rect(0, 0, 1920, 1080), rect(0, 30, 3840, 1050));
        assert_eq!(overlap(screen, area), Some(rect(0, 30, 1920, 1050)));
        assert_eq!(overlap(screen, rect(1920, 0, 10, 10)), None);
    }
}
