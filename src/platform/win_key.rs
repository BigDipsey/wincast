#[derive(Clone, Copy, Default)]
pub struct Tap {
    is_alone: bool,
}

impl Tap {
    pub fn down(self, is_win_key: bool, is_repeated: bool, has_modifier: bool) -> Self {
        match (is_win_key, is_repeated) {
            (true, true) => self,
            (true, false) => Tap { is_alone: !has_modifier },
            (false, _) => Tap { is_alone: false },
        }
    }

    pub fn is_done(self, is_win_key: bool) -> bool {
        is_win_key && self.is_alone
    }
}

#[cfg(windows)]
mod windows {
    use std::cell::Cell;
    use std::sync::{Mutex, OnceLock, mpsc};

    use async_channel::Sender;
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::Threading::*;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::Tap;
    use crate::platform::Signal;

    const OWN: usize = 0x5743_4153;
    const UNUSED_KEY: VIRTUAL_KEY = 0xe8;
    const REFUSED: &str = "Windows did not allow to watch the Windows key";

    static SIGNALS: OnceLock<Sender<Signal>> = OnceLock::new();
    static WATCHER: Mutex<Option<u32>> = Mutex::new(None);

    thread_local! {
        static TAP: Cell<Tap> = Cell::default();
    }

    pub fn send_win_key(signals: Sender<Signal>) {
        let _ = SIGNALS.set(signals);
    }

    pub fn win_key_help() -> &'static str {
        "Press the key on its own to open WinCast instead of the Start menu. Shortcuts like Win+E still work."
    }

    pub fn set_win_key(on: bool) -> Result<(), String> {
        let mut watcher = WATCHER.lock().map_err(|_| REFUSED)?;
        if let Some(thread) = watcher.take() {
            unsafe { PostThreadMessageW(thread, WM_QUIT, 0, 0) };
        }
        if on {
            let (started, start) = mpsc::channel();
            std::thread::spawn(move || watch(started));
            *watcher = Some(start.recv().map_err(|_| REFUSED)?);
        }
        Ok(())
    }

    fn watch(started: mpsc::Sender<u32>) {
        unsafe {
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), std::ptr::null_mut(), 0);
            if hook.is_null() {
                return;
            }
            let _ = started.send(GetCurrentThreadId());
            let mut message = MSG::default();
            while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {}
            UnhookWindowsHookEx(hook);
        }
    }

    unsafe extern "system" fn on_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let event = unsafe { &*(data as *const KBDLLHOOKSTRUCT) };
            if event.dwExtraInfo != OWN && is_tapped(message as u32, event.vkCode as VIRTUAL_KEY) {
                release_quietly(event.vkCode as VIRTUAL_KEY);
                if let Some(signals) = SIGNALS.get() {
                    let _ = signals.try_send(Signal::WinKey);
                }
                return 1;
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), code, message, data) }
    }

    fn is_tapped(message: u32, key: VIRTUAL_KEY) -> bool {
        let is_win_key = matches!(key, VK_LWIN | VK_RWIN);
        match message {
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let has_modifier = [VK_CONTROL, VK_MENU, VK_SHIFT].into_iter().any(is_held);
                TAP.set(TAP.get().down(is_win_key, is_held(key), has_modifier));
                false
            }
            _ => TAP.get().is_done(is_win_key),
        }
    }

    fn is_held(key: VIRTUAL_KEY) -> bool {
        unsafe { GetAsyncKeyState(key as i32) < 0 }
    }

    fn release_quietly(win_key: VIRTUAL_KEY) {
        let input = |key, flags| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: key, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: OWN } },
        };
        let inputs = [
            input(UNUSED_KEY, 0),
            input(UNUSED_KEY, KEYEVENTF_KEYUP),
            input(win_key, KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY),
        ];
        unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32) };
    }
}

#[cfg(not(windows))]
pub use crate::platform::linux::super_key::*;
#[cfg(windows)]
pub use windows::*;

#[cfg(test)]
mod tests {
    use super::Tap;

    #[test]
    fn notices_the_key_on_its_own() {
        let tap = Tap::default().down(true, false, false).down(true, true, false);
        assert!(tap.is_done(true));
        assert!(!tap.is_done(false));
    }

    #[test]
    fn leaves_combinations_to_windows() {
        assert!(!Tap::default().down(true, false, false).down(false, false, false).is_done(true));
        assert!(!Tap::default().down(true, false, true).is_done(true));
        assert!(!Tap::default().is_done(true));
    }

    #[test]
    fn starts_again_after_a_combination() {
        let combination = Tap::default().down(true, false, false).down(false, false, false);
        assert!(combination.down(true, false, false).is_done(true));
    }
}
