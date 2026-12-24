use gpui_kit::Window;

#[cfg(windows)]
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

#[cfg(not(windows))]
pub fn set_visible(_: &mut Window, _: bool) {}
