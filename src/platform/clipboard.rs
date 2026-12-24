#[cfg(windows)]
pub fn clipboard_version() -> u32 {
    unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() }
}

#[cfg(not(windows))]
pub fn clipboard_version() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};

    static VERSION: AtomicU32 = AtomicU32::new(1);
    VERSION.fetch_add(1, Ordering::Relaxed)
}
