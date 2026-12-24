use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Debug)]
#[cfg_attr(not(windows), allow(dead_code))]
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
    return Rc::new(Unsupported);
}

#[cfg(not(windows))]
struct Unsupported;

#[cfg(not(windows))]
impl SystemControl for Unsupported {
    fn run(&self, _: SystemAction) -> Result<(), String> {
        Err("This only works on Windows".to_string())
    }
}

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    use windows_sys::Win32::Foundation::LPARAM;
    use windows_sys::Win32::System::Power::SetSuspendState;
    use windows_sys::Win32::System::Shutdown::LockWorkStation;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::Shell::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    use super::{SystemAction, SystemControl};
    use crate::platform::keyboard::{press, press_with};

    const THEME_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    const NO_CONSOLE: u32 = 0x0800_0000;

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
                SystemAction::Restart => return start("shutdown", &["/r", "/t", "0"]).map(|_| ()),
                SystemAction::ShutDown => return start("shutdown", &["/s", "/t", "0"]).map(|_| ()),
                SystemAction::LogOut => return start("shutdown", &["/l"]).map(|_| ()),
                SystemAction::PlayPause => press(VK_MEDIA_PLAY_PAUSE),
                SystemAction::NextTrack => press(VK_MEDIA_NEXT_TRACK),
                SystemAction::PreviousTrack => press(VK_MEDIA_PREV_TRACK),
                SystemAction::ToggleMute => press(VK_VOLUME_MUTE),
                SystemAction::VolumeUp => press_often(VK_VOLUME_UP, 3),
                SystemAction::VolumeDown => press_often(VK_VOLUME_DOWN, 3),
                SystemAction::SetVolume(percent) => set_volume(percent),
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

    fn set_volume(percent: usize) {
        std::thread::spawn(move || {
            press_often(VK_VOLUME_DOWN, 50);
            press_often(VK_VOLUME_UP, percent.div_ceil(2));
        });
    }

    fn start(program: &str, args: &[&str]) -> Result<String, String> {
        let output =
            Command::new(program).args(args).creation_flags(NO_CONSOLE).output().map_err(|error| error.to_string())?;
        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        } else {
            Err(format!("{program} did not work"))
        }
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
            start("reg", &["query", THEME_KEY, "/v", "AppsUseLightTheme"]).is_ok_and(|text| text.contains("0x1"));
        let new = if is_light { "0" } else { "1" };
        for value in ["AppsUseLightTheme", "SystemUsesLightTheme"] {
            start("reg", &["add", THEME_KEY, "/v", value, "/t", "REG_DWORD", "/d", new, "/f"])?;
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
