use std::sync::mpsc::Sender as Answer;

pub enum Signal {
    Hotkey(u32),
    #[cfg_attr(not(windows), allow(dead_code))]
    WinKey,
    #[cfg_attr(windows, allow(dead_code))]
    Toggle(Answer<()>),
}

#[cfg(windows)]
mod windows {
    use async_channel::{Receiver, Sender};
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};

    use super::Signal;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    pub fn claim_instance(_: Sender<Signal>, _: bool) -> bool {
        let name = wide("WinCast is running");
        unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
        let is_first = unsafe { GetLastError() != ERROR_ALREADY_EXISTS };
        if !is_first {
            println!("WinCast is already running");
        }
        is_first
    }

    pub fn wait_for_desktop(_: &Receiver<Signal>) {}

    pub fn show_error(text: &str) {
        let (text, title) = (wide(text), wide("WinCast"));
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
    }
}

#[cfg(not(windows))]
mod linux {
    pub use crate::platform::linux::instance::claim_instance;
    pub use crate::platform::linux::startup::wait_for_desktop;

    pub fn show_error(text: &str) {
        eprintln!("{text}");
    }
}

#[cfg(not(windows))]
pub use linux::*;
#[cfg(windows)]
pub use windows::*;
