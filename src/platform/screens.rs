use windows_sys::Win32::Foundation::{LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR};

pub fn screens() -> Vec<HMONITOR> {
    let mut list: Vec<HMONITOR> = Vec::new();
    let target = &mut list as *mut Vec<HMONITOR> as LPARAM;
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(add_screen), target) };
    list
}

unsafe extern "system" fn add_screen(screen: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> i32 {
    unsafe { (*(list as *mut Vec<HMONITOR>)).push(screen) };
    1
}
