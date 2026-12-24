#[cfg(windows)]
mod windows {
    use std::sync::atomic::{AtomicIsize, Ordering};

    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use crate::platform::keyboard::press_paste_soon;

    static PREVIOUS: AtomicIsize = AtomicIsize::new(0);

    pub fn remember_window() {
        unsafe {
            let window = GetForegroundWindow();
            let mut process = 0;
            GetWindowThreadProcessId(window, &mut process);
            if process != std::process::id() {
                PREVIOUS.store(window as isize, Ordering::Relaxed);
            }
        }
    }

    pub fn previous_window() -> Option<HWND> {
        let window = PREVIOUS.load(Ordering::Relaxed) as HWND;
        (!window.is_null() && unsafe { IsWindow(window) } != 0).then_some(window)
    }

    pub fn paste() {
        if let Some(window) = previous_window() {
            unsafe { SetForegroundWindow(window) };
        }
        press_paste_soon();
    }
}

#[cfg(not(windows))]
mod other {
    pub fn remember_window() {}

    pub fn paste() {}
}

#[cfg(not(windows))]
pub use other::*;
#[cfg(windows)]
pub use windows::*;
