#[cfg(windows)]
mod windows {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    pub fn is_only_instance() -> bool {
        let name = wide("WinCast is running");
        unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        unsafe { GetLastError() != ERROR_ALREADY_EXISTS }
    }

    pub fn show_error(text: &str) {
        let (text, title) = (wide(text), wide("WinCast"));
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
    }
}

#[cfg(not(windows))]
mod other {
    pub fn is_only_instance() -> bool {
        true
    }

    pub fn show_error(text: &str) {
        eprintln!("{text}");
    }
}

#[cfg(not(windows))]
pub use other::*;
#[cfg(windows)]
pub use windows::*;
