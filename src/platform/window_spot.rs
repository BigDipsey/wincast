use super::window_layout::Rect;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Spot {
    pub across: f32,
    pub down: f32,
    pub margin: f32,
}

impl Spot {
    pub fn read(text: &str, margin: f32) -> Option<Self> {
        let mut spot = Spot { across: 0.5, down: 0.5, margin };
        for word in text.to_lowercase().split([' ', '-', '_']).filter(|word| !word.is_empty()) {
            match word {
                "center" => {}
                "left" => spot.across = 0.,
                "right" => spot.across = 1.,
                "top" => spot.down = 0.,
                "bottom" => spot.down = 1.,
                _ => return None,
            }
        }
        Some(spot)
    }

    pub fn place(self, area: Rect, w: i32, h: i32) -> (i32, i32) {
        let at = |start: i32, free: i32, part: f32| {
            let margin = self.margin.min(free as f32 / 2.).max(0.);
            start + (margin + (free as f32 - 2. * margin) * part).round() as i32
        };
        (at(area.x, (area.w - w).max(0), self.across), at(area.y, (area.h - h).max(0), self.down))
    }
}

#[cfg(windows)]
pub fn move_window(window: windows_sys::Win32::Foundation::HWND, spot: Spot) {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const TRIES: usize = 2;

    unsafe {
        let mut pointer = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pointer);
        let screen = MonitorFromPoint(pointer, MONITOR_DEFAULTTOPRIMARY);
        let empty = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let size = size_of::<MONITORINFO>() as u32;
        let mut info = MONITORINFO { cbSize: size, rcMonitor: empty, rcWork: empty, dwFlags: 0 };
        if GetMonitorInfoW(screen, &mut info) == 0 {
            return;
        }
        let area = rect(info.rcWork);
        for _ in 0..TRIES {
            let mut now = empty;
            GetWindowRect(window, &mut now);
            let (now, scale) = (rect(now), GetDpiForWindow(window).max(96) as f32 / 96.);
            let (x, y) = Spot { margin: spot.margin * scale, ..spot }.place(area, now.w, now.h);
            let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
            SetWindowPos(window, std::ptr::null_mut(), x, y, 0, 0, flags);
        }
    }

    fn rect(rect: RECT) -> Rect {
        Rect { x: rect.left, y: rect.top, w: rect.right - rect.left, h: rect.bottom - rect.top }
    }
}

#[cfg(test)]
mod tests {
    use super::{Rect, Spot};

    const AREA: Rect = Rect { x: 100, y: 0, w: 1000, h: 800 };

    fn place(text: &str) -> (i32, i32) {
        Spot::read(text, 50.).unwrap().place(AREA, 400, 200)
    }

    #[test]
    fn finds_every_corner() {
        assert_eq!(place("center"), (400, 300));
        assert_eq!(place("bottom"), (400, 550));
        assert_eq!(place("Top-Left"), (150, 50));
        assert_eq!(place("bottom right"), (650, 550));
    }

    #[test]
    fn stays_on_the_screen() {
        assert_eq!(Spot::read("top", 5000.).unwrap().place(AREA, 400, 200), (400, 300));
        assert_eq!(Spot::read("top left", 50.).unwrap().place(AREA, 4000, 2000), (100, 0));
        assert_eq!(Spot::read("somewhere", 0.), None);
    }
}
