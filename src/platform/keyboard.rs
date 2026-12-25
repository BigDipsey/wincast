use std::time::Duration;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;

pub fn key(code: VIRTUAL_KEY, down: bool) {
    let flags = if down { 0 } else { KEYEVENTF_KEYUP };
    let ki = KEYBDINPUT { wVk: code, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    let input = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } };
    unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
}

pub fn press(code: VIRTUAL_KEY) {
    key(code, true);
    key(code, false);
}

pub fn press_with(modifier: VIRTUAL_KEY, code: VIRTUAL_KEY) {
    key(modifier, true);
    press(code);
    key(modifier, false);
}

pub fn release(keys: &[VIRTUAL_KEY]) {
    for held in keys {
        if unsafe { GetAsyncKeyState(*held as i32) } < 0 {
            key(*held, false);
        }
    }
}

pub fn press_paste_soon() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(150));
        release(&[VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]);
        press_with(VK_CONTROL, VK_V);
    });
}
