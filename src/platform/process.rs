#[cfg(windows)]
mod windows {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    pub fn is_only_instance() -> bool {
        let name = wide("WinCast is running");
        unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        unsafe { GetLastError() != ERROR_ALREADY_EXISTS }
    }
}

#[cfg(not(windows))]
mod other {
    pub fn is_only_instance() -> bool {
        true
    }
}

#[cfg(not(windows))]
pub use other::*;
#[cfg(windows)]
pub use windows::*;
