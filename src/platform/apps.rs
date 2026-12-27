use std::path::PathBuf;

#[cfg(windows)]
mod shortcuts {
    use std::path::{Path, PathBuf};

    use windows::Win32::UI::Shell::{FindExecutableW, ShellExecuteW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, w};

    use crate::platform::walk::walk;

    const SMALLEST_SUCCESS: usize = 32;
    const LONGEST_PATH: usize = 260;

    pub fn installed_apps() -> Vec<(String, PathBuf)> {
        let bases = ["APPDATA", "PROGRAMDATA"].into_iter().filter_map(std::env::var_os);
        let start_menu = ["Microsoft", "Windows", "Start Menu", "Programs"];
        let folders = bases.map(|base| start_menu.iter().fold(PathBuf::from(base), |path, part| path.join(part)));
        let files = folders.flat_map(|folder| walk(&folder));
        files.filter_map(|(name, path)| Some((name.strip_suffix(".lnk")?.to_string(), path))).collect()
    }

    pub fn start_as_admin(path: &Path) -> Result<(), String> {
        let ending = path.extension().map(|ending| ending.to_string_lossy().to_lowercase()).unwrap_or_default();
        let file = format!("\"{}\"", path.display());
        match ending.as_str() {
            "exe" | "com" | "bat" | "cmd" | "msc" | "lnk" => run_elevated(&HSTRING::from(path), ""),
            "msi" => run_elevated(&HSTRING::from("msiexec.exe"), &format!("/i {file}")),
            _ => run_elevated(&default_program(path)?, &file),
        }
    }

    pub fn run_elevated(program: &HSTRING, arguments: &str) -> Result<(), String> {
        let arguments = HSTRING::from(arguments);
        let result = unsafe { ShellExecuteW(None, w!("runas"), program, &arguments, None, SW_SHOWNORMAL) };
        if result.0 as usize > SMALLEST_SUCCESS { Ok(()) } else { Err("Not started as administrator".to_string()) }
    }

    fn default_program(file: &Path) -> Result<HSTRING, String> {
        let mut program = [0; LONGEST_PATH];
        let result = unsafe { FindExecutableW(&HSTRING::from(file), None, &mut program) };
        let length = program.iter().position(|letter| *letter == 0).unwrap_or(0);
        if result.0 as usize <= SMALLEST_SUCCESS || length == 0 {
            return Err("No program found that opens this as administrator".to_string());
        }
        Ok(HSTRING::from_wide(&program[..length]))
    }

    pub fn start_app(path: &Path) -> Result<(), String> {
        open::that_detached(path).map_err(|error| format!("Could not open it: {error}"))
    }
}

const PROGRAM_ENDINGS: &[&str] = if cfg!(windows) { &[".exe", ".cmd", ".bat", ".msc", ""] } else { &[""] };

pub fn find_program(name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains(['/', '\\']) {
        return None;
    }
    let folders = std::env::var_os("PATH")?;
    let files = std::env::split_paths(&folders)
        .flat_map(|folder| PROGRAM_ENDINGS.iter().map(move |ending| folder.join(format!("{name}{ending}"))));
    files.into_iter().find(|file| file.is_file())
}

#[cfg(not(windows))]
pub use crate::platform::linux::apps::{installed_apps, start_app, start_as_admin};
#[cfg(windows)]
pub use shortcuts::*;
