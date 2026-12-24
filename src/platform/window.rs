#[cfg(windows)]
mod windows {
    use gpui_kit::{Application, Window, WindowKind};

    pub fn application() -> Application {
        gpui_kit::application()
    }

    pub fn window_kind() -> WindowKind {
        WindowKind::PopUp
    }

    pub fn prepare_window(_: &mut Window, _: bool) {}

    pub fn is_focused(window: &Window) -> bool {
        window.is_window_active()
    }

    pub fn set_visible(window: &mut Window, visible: bool) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOW, ShowWindowAsync};

        let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            let hwnd = win32.hwnd.get() as *mut core::ffi::c_void;
            unsafe { ShowWindowAsync(hwnd, if visible { SW_SHOW } else { SW_HIDE }) };
        }
        if visible {
            window.activate_window();
        }
    }
}

#[cfg(not(windows))]
pub use crate::platform::linux::window::*;
#[cfg(windows)]
pub use windows::*;
