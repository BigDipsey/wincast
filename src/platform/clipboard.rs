#[cfg(windows)]
pub fn clipboard_version() -> u32 {
    unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() }
}

#[cfg(not(windows))]
pub use crate::platform::linux::clipboard::clipboard_version;
