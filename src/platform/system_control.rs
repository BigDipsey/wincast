use std::rc::Rc;

use crate::platform::Level;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SystemAction {
    Lock,
    Sleep,
    SleepDisplays,
    Restart,
    ShutDown,
    LogOut,
    PlayPause,
    NextTrack,
    PreviousTrack,
    ToggleMute,
    VolumeUp,
    VolumeDown,
    SetVolume(usize),
    Brightness(Level),
    ToggleNightLight,
    CaptureScreen,
    CaptureArea,
    ShowDesktop,
    ToggleAppearance,
    OpenRecycleBin,
    EmptyRecycleBin,
}

pub trait SystemControl {
    fn run(&self, action: SystemAction) -> Result<(), String>;
}

pub fn system_control() -> Rc<dyn SystemControl> {
    #[cfg(windows)]
    return Rc::new(windows::WindowsSystem);
    #[cfg(not(windows))]
    return Rc::new(crate::platform::linux::system::LinuxSystem);
}

#[cfg(windows)]
mod windows {
    use std::process::Command;

    use windows_sys::Win32::Foundation::LPARAM;
    use windows_sys::Win32::System::Power::SetSuspendState;
    use windows_sys::Win32::System::Shutdown::LockWorkStation;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::Shell::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::{SystemAction, SystemControl};
    use crate::platform::brightness::set_brightness;
    use crate::platform::command::output_of;
    use crate::platform::keyboard::{press, press_with, release};
    use crate::platform::night_light::toggle_night_light;
    use crate::platform::volume::set_volume;

    const THEME_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

    pub struct WindowsSystem;

    impl SystemControl for WindowsSystem {
        fn run(&self, action: SystemAction) -> Result<(), String> {
            match action {
                SystemAction::Lock => {
                    unsafe { LockWorkStation() };
                }
                SystemAction::Sleep => {
                    std::thread::spawn(|| unsafe { SetSuspendState(false, false, false) });
                }
                SystemAction::SleepDisplays => unsafe {
                    SendNotifyMessageW(HWND_BROADCAST, WM_SYSCOMMAND, SC_MONITORPOWER as usize, 2);
                },
                SystemAction::Restart => return output_of("shutdown", &["/r", "/t", "0"]).map(|_| ()),
                SystemAction::ShutDown => return output_of("shutdown", &["/s", "/t", "0"]).map(|_| ()),
                SystemAction::LogOut => return output_of("shutdown", &["/l"]).map(|_| ()),
                SystemAction::PlayPause => press(VK_MEDIA_PLAY_PAUSE),
                SystemAction::NextTrack => press(VK_MEDIA_NEXT_TRACK),
                SystemAction::PreviousTrack => press(VK_MEDIA_PREV_TRACK),
                SystemAction::ToggleMute => press(VK_VOLUME_MUTE),
                SystemAction::VolumeUp => press_often(VK_VOLUME_UP, 3),
                SystemAction::VolumeDown => press_often(VK_VOLUME_DOWN, 3),
                SystemAction::SetVolume(percent) => return set_volume(percent),
                SystemAction::Brightness(level) => return set_brightness(level),
                SystemAction::ToggleNightLight => return toggle_night_light(),
                SystemAction::CaptureScreen => capture_screen(),
                SystemAction::CaptureArea => return capture_area(),
                SystemAction::ShowDesktop => press_with(VK_LWIN, VK_D),
                SystemAction::ToggleAppearance => return toggle_appearance(),
                SystemAction::OpenRecycleBin => return open_recycle_bin(),
                SystemAction::EmptyRecycleBin => return empty_recycle_bin(),
            }
            Ok(())
        }
    }

    fn press_often(code: VIRTUAL_KEY, times: usize) {
        (0..times).for_each(|_| press(code));
    }

    fn capture_screen() {
        release(&[VK_MENU, VK_SHIFT, VK_CONTROL]);
        press_with(VK_LWIN, VK_SNAPSHOT);
    }

    fn capture_area() -> Result<(), String> {
        open::that_detached("ms-screenclip:").map_err(|error| format!("Could not start it: {error}"))
    }

    fn open_recycle_bin() -> Result<(), String> {
        Command::new("explorer").arg("shell:RecycleBinFolder").spawn().map(|_| ()).map_err(|error| error.to_string())
    }

    fn empty_recycle_bin() -> Result<(), String> {
        let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
        match unsafe { SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), flags) } {
            0 => Ok(()),
            _ => Err("The Recycle Bin is already empty".to_string()),
        }
    }

    fn toggle_appearance() -> Result<(), String> {
        let is_light =
            output_of("reg", &["query", THEME_KEY, "/v", "AppsUseLightTheme"]).is_ok_and(|text| text.contains("0x1"));
        let new = if is_light { "0" } else { "1" };
        for value in ["AppsUseLightTheme", "SystemUsesLightTheme"] {
            output_of("reg", &["add", THEME_KEY, "/v", value, "/t", "REG_DWORD", "/d", new, "/f"])?;
        }
        std::thread::spawn(|| {
            let what: Vec<u16> = "ImmersiveColorSet\0".encode_utf16().collect();
            let what = what.as_ptr() as LPARAM;
            let answer = std::ptr::null_mut();
            unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, what, SMTO_ABORTIFHUNG, 200, answer) };
        });
        Ok(())
    }
}
