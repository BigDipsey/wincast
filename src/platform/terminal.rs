use std::path::{Path, PathBuf};

type Prepare = fn(&str, &Path, &Path) -> std::io::Result<Vec<String>>;

#[derive(Clone)]
pub struct Shell {
    pub name: &'static str,
    pub keywords: &'static [&'static str],
    pub program: PathBuf,
    pub prepare: Prepare,
}

pub struct Tab {
    #[cfg_attr(not(windows), allow(dead_code))]
    pub title: String,
    pub folder: PathBuf,
    pub program: String,
    pub arguments: Vec<String>,
}

pub fn open_terminal(shell: &Shell, command: &str, folder: &Path, file: &Path, is_admin: bool) -> Result<(), String> {
    if !folder.is_dir() {
        return Err(format!("{} does not exist", folder.display()));
    }
    let text = if is_admin { admin_command(command) } else { command.to_string() };
    let arguments = (shell.prepare)(&text, folder, file).map_err(|error| format!("Could not save it: {error}"))?;
    let title = if command.is_empty() { shell.name } else { command };
    let program = shell.program.to_string_lossy().into_owned();
    open_tab(&Tab { title: title.to_string(), folder: folder.to_path_buf(), program, arguments }, is_admin)
}

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use windows::core::HSTRING;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
    use windows_sys::w;

    use super::{Shell, Tab};
    use crate::platform::apps::run_elevated;
    use crate::platform::terminal_start::{cmd, command_line, git_bash, new_tab, powershell, wsl};

    const NEW_CONSOLE: u32 = 0x10;

    pub fn installed_shells() -> Vec<Shell> {
        let shell = |name, keywords, program: Option<PathBuf>, prepare| {
            program.map(|program| Shell { name, keywords, program, prepare })
        };
        let linux = find("wsl.exe").filter(|_| has_linux());
        let shells = [
            shell("PowerShell", &["pwsh", "powershell"], find("pwsh.exe"), powershell as super::Prepare),
            shell("Windows PowerShell", &["powershell"], find("powershell.exe"), powershell),
            shell("Command Prompt", &["cmd"], find("cmd.exe"), cmd),
            shell("Git Bash", &["bash", "git"], find_git_bash(), git_bash),
            shell("WSL", &["wsl", "linux", "ubuntu"], linux, wsl),
        ];
        shells.into_iter().flatten().collect()
    }

    fn find(name: &str) -> Option<PathBuf> {
        let folders = std::env::var_os("PATH")?;
        let mut files = std::env::split_paths(&folders).map(|folder| folder.join(name));
        files.find(|file| file.symlink_metadata().is_ok())
    }

    fn find_git_bash() -> Option<PathBuf> {
        let base = |name: &str, rest: &str| Some(PathBuf::from(std::env::var_os(name)?).join(rest));
        let folders = [
            base("ProgramFiles", "Git"),
            base("LOCALAPPDATA", r"Programs\Git"),
            base("USERPROFILE", r"scoop\apps\git\current"),
        ];
        folders.into_iter().flatten().map(|folder| folder.join(r"bin\bash.exe")).find(|file| file.is_file())
    }

    fn has_linux() -> bool {
        let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Lxss");
        let (kind, value, size) = (std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        unsafe {
            RegGetValueW(HKEY_CURRENT_USER, key, w!("DefaultDistribution"), RRF_RT_REG_SZ, kind, value, size) == 0
        }
    }

    pub fn admin_command(command: &str) -> String {
        command.to_string()
    }

    pub fn open_tab(tab: &Tab, is_admin: bool) -> Result<(), String> {
        unsafe { AllowSetForegroundWindow(ASFW_ANY) };
        let terminal = find("wt.exe");
        let arguments = if terminal.is_some() { new_tab(tab, is_admin) } else { tab.arguments.clone() };
        let program = terminal.unwrap_or_else(|| PathBuf::from(&tab.program));
        if is_admin {
            return run_elevated(&HSTRING::from(program.as_path()), &command_line(&arguments));
        }
        start(&program, &arguments, &tab.folder).map_err(|error| format!("Could not open the terminal: {error}"))
    }

    fn start(program: &Path, arguments: &[String], folder: &Path) -> std::io::Result<()> {
        let mut command = Command::new(program);
        command.raw_arg(command_line(arguments)).current_dir(folder).creation_flags(NEW_CONSOLE).spawn().map(|_| ())
    }
}

#[cfg(not(windows))]
pub use crate::platform::linux::terminal::installed_shells;
#[cfg(not(windows))]
use crate::platform::linux::terminal::{admin_command, open_tab};
#[cfg(windows)]
pub use windows::installed_shells;
#[cfg(windows)]
use windows::{admin_command, open_tab};
