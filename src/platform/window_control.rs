use std::rc::Rc;

use crate::platform::window_layout::Placement;

#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum WindowAction {
    Place(Placement),
    Maximize,
    Minimize,
    Restore,
    NextDisplay,
    PreviousDisplay,
}

pub trait WindowControl {
    fn run(&self, action: WindowAction) -> Result<(), String>;
}

pub fn window_control() -> Rc<dyn WindowControl> {
    #[cfg(windows)]
    return Rc::new(windows::WindowsWindows::default());
    #[cfg(not(windows))]
    return Rc::new(Unsupported);
}

#[cfg(not(windows))]
struct Unsupported;

#[cfg(not(windows))]
impl WindowControl for Unsupported {
    fn run(&self, _: WindowAction) -> Result<(), String> {
        Err("This only works on Windows".to_string())
    }
}

#[cfg(windows)]
mod windows {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::ffi::c_void;

    use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::{WindowAction, WindowControl};
    use crate::platform::previous_window::previous_window;
    use crate::platform::window_layout::{Rect, place, place_on_other_screen};

    const EMPTY: RECT = RECT { left: 0, top: 0, right: 0, bottom: 0 };

    #[derive(Default)]
    pub struct WindowsWindows {
        old_places: RefCell<HashMap<isize, Rect>>,
    }

    impl WindowControl for WindowsWindows {
        fn run(&self, action: WindowAction) -> Result<(), String> {
            let window = previous_window().ok_or("No window to move")?;
            match action {
                WindowAction::Maximize => show(window, SW_MAXIMIZE),
                WindowAction::Minimize => show(window, SW_MINIMIZE),
                _ => return self.move_window(window, action),
            }
            Ok(())
        }
    }

    impl WindowsWindows {
        fn move_window(&self, window: HWND, action: WindowAction) -> Result<(), String> {
            if unsafe { IsZoomed(window) != 0 || IsIconic(window) != 0 } {
                show(window, SW_RESTORE);
            }
            let frame = Frame::of(window);
            let now = rect(frame.visible);
            let screen = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) };
            let mut old_places = self.old_places.borrow_mut();
            let new = match action {
                WindowAction::Restore => {
                    old_places.remove(&(window as isize)).ok_or("This window was not moved yet")?
                }
                WindowAction::NextDisplay => place_on_other_screen(now, area(screen), area(other_screen(screen, 1)?)),
                WindowAction::PreviousDisplay => {
                    place_on_other_screen(now, area(screen), area(other_screen(screen, -1)?))
                }
                WindowAction::Place(placement) => place(placement, area(screen), now),
                WindowAction::Maximize | WindowAction::Minimize => return Ok(()),
            };
            if action != WindowAction::Restore {
                old_places.entry(window as isize).or_insert(now);
            }
            frame.move_to(window, new)
        }
    }

    struct Frame {
        outer: RECT,
        visible: RECT,
    }

    impl Frame {
        fn of(window: HWND) -> Self {
            let (mut outer, mut visible) = (EMPTY, EMPTY);
            let size = size_of::<RECT>() as u32;
            unsafe {
                GetWindowRect(window, &mut outer);
                let target = &mut visible as *mut RECT as *mut c_void;
                if DwmGetWindowAttribute(window, DWMWA_EXTENDED_FRAME_BOUNDS as u32, target, size) != 0 {
                    visible = outer;
                }
            }
            Frame { outer, visible }
        }

        fn move_to(&self, window: HWND, new: Rect) -> Result<(), String> {
            let (left, top) = (self.visible.left - self.outer.left, self.visible.top - self.outer.top);
            let (right, bottom) = (self.outer.right - self.visible.right, self.outer.bottom - self.visible.bottom);
            let (w, h) = (new.w + left + right, new.h + top + bottom);
            let flags = SWP_NOZORDER | SWP_NOACTIVATE;
            match unsafe { SetWindowPos(window, std::ptr::null_mut(), new.x - left, new.y - top, w, h, flags) } {
                0 => Err("Windows does not allow moving this window".to_string()),
                _ => Ok(()),
            }
        }
    }

    fn show(window: HWND, how: SHOW_WINDOW_CMD) {
        unsafe { ShowWindow(window, how) };
    }

    fn rect(r: RECT) -> Rect {
        Rect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
    }

    fn area(screen: HMONITOR) -> Rect {
        let size = size_of::<MONITORINFO>() as u32;
        let mut info = MONITORINFO { cbSize: size, rcMonitor: EMPTY, rcWork: EMPTY, dwFlags: 0 };
        unsafe { GetMonitorInfoW(screen, &mut info) };
        rect(info.rcWork)
    }

    unsafe extern "system" fn add_screen(screen: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> i32 {
        unsafe { (*(list as *mut Vec<HMONITOR>)).push(screen) };
        1
    }

    fn screens() -> Vec<HMONITOR> {
        let mut list: Vec<HMONITOR> = Vec::new();
        let target = &mut list as *mut Vec<HMONITOR> as LPARAM;
        unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(add_screen), target) };
        list.sort_by_key(|screen| (area(*screen).x, area(*screen).y));
        list
    }

    fn other_screen(screen: HMONITOR, step: isize) -> Result<HMONITOR, String> {
        let screens = screens();
        if screens.len() < 2 {
            return Err("There is only one display".to_string());
        }
        let at = screens.iter().position(|other| *other == screen).unwrap_or(0) as isize;
        Ok(screens[(at + step).rem_euclid(screens.len() as isize) as usize])
    }
}
