#[cfg(windows)]
mod shortcuts {
    use std::path::{Path, PathBuf};

    use crate::platform::walk::walk;

    const SMALLEST_SUCCESS: usize = 32;

    pub fn installed_apps() -> Vec<(String, PathBuf)> {
        let bases = ["APPDATA", "PROGRAMDATA"].into_iter().filter_map(std::env::var_os);
        let start_menu = ["Microsoft", "Windows", "Start Menu", "Programs"];
        let folders = bases.map(|base| start_menu.iter().fold(PathBuf::from(base), |path, part| path.join(part)));
        let files = folders.flat_map(|folder| walk(&folder));
        files.filter_map(|(name, path)| Some((name.strip_suffix(".lnk")?.to_string(), path))).collect()
    }

    pub fn start_as_admin(path: &Path) -> Result<(), String> {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, w};

        let result = unsafe { ShellExecuteW(None, w!("runas"), &HSTRING::from(path), None, None, SW_SHOWNORMAL) };
        if result.0 as usize > SMALLEST_SUCCESS { Ok(()) } else { Err("Not started as administrator".to_string()) }
    }

    pub fn start_app(path: &Path) -> Result<(), String> {
        open::that_detached(path).map_err(|error| format!("Could not open it: {error}"))
    }
}

#[cfg(not(windows))]
pub use crate::platform::linux::apps::{installed_apps, start_app, start_as_admin};
#[cfg(windows)]
pub use shortcuts::*;
