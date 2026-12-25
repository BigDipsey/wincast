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
mod windows {
    use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::{Rect, Spot};

    const TRIES: usize = 2;
    const NORMAL_DPI: u32 = 96;

    pub fn remove_frame(window: HWND) {
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        unsafe {
            let shown = GetWindowLongPtrW(window, GWL_STYLE) as u32 & WS_VISIBLE;
            SetWindowLongPtrW(window, GWL_STYLE, (WS_POPUP | WS_CLIPSIBLINGS | shown) as _);
            SetWindowPos(window, std::ptr::null_mut(), 0, 0, 0, 0, flags);
        }
    }

    pub fn move_window(window: HWND, (width, height): (f32, f32), spot: Spot) {
        let Some(area) = area_with_pointer() else { return };
        for _ in 0..TRIES {
            let scale = unsafe { GetDpiForWindow(window) }.max(NORMAL_DPI) as f32 / NORMAL_DPI as f32;
            let (w, h) = ((width * scale).round() as i32, (height * scale).round() as i32);
            let (x, y) = Spot { margin: spot.margin * scale, ..spot }.place(area, w, h);
            unsafe { SetWindowPos(window, std::ptr::null_mut(), x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
    }

    fn area_with_pointer() -> Option<Rect> {
        let mut pointer = POINT { x: 0, y: 0 };
        let empty = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let size = size_of::<MONITORINFO>() as u32;
        let mut info = MONITORINFO { cbSize: size, rcMonitor: empty, rcWork: empty, dwFlags: 0 };
        let is_known = unsafe {
            GetCursorPos(&mut pointer);
            GetMonitorInfoW(MonitorFromPoint(pointer, MONITOR_DEFAULTTOPRIMARY), &mut info) != 0
        };
        let area = info.rcWork;
        let area = Rect { x: area.left, y: area.top, w: area.right - area.left, h: area.bottom - area.top };
        is_known.then_some(area)
    }
}

#[cfg(windows)]
pub use windows::*;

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
