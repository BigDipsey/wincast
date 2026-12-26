#[cfg(windows)]
mod windows {
    use gpui_kit::{Application, Pixels, Size, Window, WindowDecorations, WindowKind};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOW, ShowWindowAsync};

    use crate::platform::Spot;
    use crate::platform::window_spot::{move_window, remove_frame};

    pub fn application() -> Application {
        gpui_kit::application()
    }

    pub fn window_kind() -> WindowKind {
        WindowKind::PopUp
    }

    pub fn window_decorations() -> WindowDecorations {
        WindowDecorations::Client
    }

    pub fn prepare_window(window: &mut Window, is_hidden: bool, size: Size<Pixels>, spot: Spot) {
        if let Some(hwnd) = handle(window) {
            remove_frame(hwnd);
        }
        if !is_hidden {
            show_window(window, size, spot);
        }
    }

    pub fn is_focused(window: &Window) -> bool {
        window.is_window_active()
    }

    pub fn show_window(window: &mut Window, size: Size<Pixels>, spot: Spot) {
        let size = (f32::from(size.width), f32::from(size.height));
        let Some(hwnd) = handle(window) else { return };
        move_window(hwnd, size, spot);
        unsafe { ShowWindowAsync(hwnd, SW_SHOW) };
        window.activate_window();
        window.on_next_frame(move |window, cx| {
            if let Some(hwnd) = handle(window) {
                move_window(hwnd, size, spot);
                window.bounds_changed(cx);
            }
        });
    }

    pub fn hide_window(window: &mut Window) {
        if let Some(hwnd) = handle(window) {
            unsafe { ShowWindowAsync(hwnd, SW_HIDE) };
        }
    }

    fn handle(window: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(win32) => Some(win32.hwnd.get() as HWND),
            _ => None,
        }
    }
}

#[cfg(not(windows))]
pub use crate::platform::linux::window::*;
#[cfg(windows)]
pub use windows::*;
