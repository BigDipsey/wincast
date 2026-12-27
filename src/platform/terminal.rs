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

pub fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

#[cfg(any(windows, test))]
mod text {
    use std::path::{Path, PathBuf};

    use super::{Tab, quoted};

    const WINDOW: &str = "wincast";
    const ADMIN_WINDOW: &str = "wincast-admin";
    const LONGEST_TITLE: usize = 40;
    const QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];
    const LOGIN: &str = "export CHERE_INVOKING=1
[ -f /etc/profile ] && . /etc/profile
if [ -f ~/.bash_profile ]; then . ~/.bash_profile; elif [ -f ~/.profile ]; then . ~/.profile; fi
[ -f ~/.bashrc ] && . ~/.bashrc
";

    fn save(file: &Path, ending: &str, text: String) -> std::io::Result<PathBuf> {
        let file = file.with_extension(ending);
        std::fs::write(&file, text)?;
        Ok(file)
    }

    fn words(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    pub fn powershell(command: &str, folder: &Path, file: &Path) -> std::io::Result<Vec<String>> {
        let quoted = |text: &str| {
            let letters = text.chars().flat_map(|c| [Some(c), QUOTES.contains(&c).then_some(c)]);
            format!("'{}'", letters.flatten().collect::<String>())
        };
        if command.is_empty() {
            return Ok(Vec::new());
        }
        let line = quoted(&format!("PS {}> {command}", folder.display()));
        let file = save(file, "txt", format!("Write-Host {line}\r\n{command}\r\n"))?;
        let read = format!("Get-Content -Raw -Encoding UTF8 -LiteralPath {}", quoted(&file.to_string_lossy()));
        Ok(words(&["-NoExit", "-Command", &format!(". ([scriptblock]::Create(({read})))")]))
    }

    pub fn cmd(command: &str, _: &Path, file: &Path) -> std::io::Result<Vec<String>> {
        if command.is_empty() {
            return Ok(Vec::new());
        }
        let file = save(file, "cmd", format!("@chcp 65001>nul\r\n{command}\r\n"))?;
        Ok(words(&["/k", &file.to_string_lossy()]))
    }

    fn login_bash(command: &str, file: &Path) -> std::io::Result<String> {
        let line = quoted(&format!("$ {command}"));
        let start = format!("printf '%s\\n' {line}\nhistory -s -- {}\n{command}\n", quoted(command));
        let start = if command.is_empty() { String::new() } else { start };
        Ok(save(file, "sh", format!("{LOGIN}{start}"))?.to_string_lossy().replace('\\', "/"))
    }

    pub fn git_bash(command: &str, _: &Path, file: &Path) -> std::io::Result<Vec<String>> {
        Ok(words(&["--init-file", &login_bash(command, file)?, "-i"]))
    }

    pub fn wsl(command: &str, _: &Path, file: &Path) -> std::io::Result<Vec<String>> {
        let file = login_bash(command, file)?;
        let file = match file.split_once(":/") {
            Some((drive, rest)) => format!("/mnt/{}/{rest}", drive.to_lowercase()),
            None => file,
        };
        Ok(words(&["-e", "bash", "--init-file", &file, "-i"]))
    }

    pub fn new_tab(tab: &Tab, is_admin: bool) -> Vec<String> {
        let title: String = tab.title.replace('"', "'").trim_start_matches('-').chars().take(LONGEST_TITLE).collect();
        let window = if is_admin { ADMIN_WINDOW } else { WINDOW };
        let folder = tab.folder.to_string_lossy().into_owned();
        let start = ["-w", window, "new-tab", "--suppressApplicationTitle", "--title", &title, "-d", &folder];
        let all = words(&start).into_iter().chain([tab.program.clone()]).chain(tab.arguments.iter().cloned());
        all.map(|word| word.replace(';', "\\;")).collect()
    }

    pub fn command_line(words: &[String]) -> String {
        words.iter().map(|word| argument(word)).collect::<Vec<_>>().join(" ")
    }

    fn argument(word: &str) -> String {
        if !word.is_empty() && !word.contains([' ', '\t', '"']) {
            return word.to_string();
        }
        let (mut quoted, mut slashes) = ("\"".to_string(), 0);
        for letter in word.chars() {
            if letter == '"' {
                quoted.push_str(&"\\".repeat(slashes + 1));
            }
            slashes = if letter == '\\' { slashes + 1 } else { 0 };
            quoted.push(letter);
        }
        format!("{quoted}{}\"", "\\".repeat(slashes))
    }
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

    use super::text::{cmd, command_line, git_bash, new_tab, powershell, wsl};
    use super::{Shell, Tab};
    use crate::platform::apps::run_elevated;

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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::Tab;
    use super::text::{cmd, command_line, git_bash, new_tab, powershell, wsl};

    #[test]
    fn keeps_the_command_out_of_the_command_line() {
        let folder = std::env::temp_dir().join(format!("wincast terminal {}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let (file, place) = (folder.join("1"), Path::new("it's"));
        let command = "echo \"a; b\" | more";
        let read = |ending: &str| std::fs::read_to_string(file.with_extension(ending)).unwrap();
        for prepare in [powershell, cmd, git_bash, wsl] {
            assert!(prepare(command, place, &file).unwrap().iter().all(|word| !word.contains(['"', ';', '|'])));
        }
        assert_eq!(read("txt"), "Write-Host 'PS it''s> echo \"a; b\" | more'\r\necho \"a; b\" | more\r\n");
        assert_eq!(read("cmd"), "@chcp 65001>nul\r\necho \"a; b\" | more\r\n");
        assert!(read("sh").ends_with("\necho \"a; b\" | more\n"));
        assert!(powershell("", place, &file).unwrap().is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn opens_tabs_in_its_own_window() {
        let tab = Tab {
            title: "echo \"a\"; b".to_string(),
            folder: PathBuf::from("C:\\My Files\\"),
            program: "cmd.exe".to_string(),
            arguments: vec!["/k".to_string(), "C:\\1.cmd".to_string()],
        };
        let start = "-w wincast new-tab --suppressApplicationTitle --title \"echo 'a'\\; b\" -d \"C:\\My Files\\\\\"";
        assert_eq!(command_line(&new_tab(&tab, false)), format!("{start} cmd.exe /k C:\\1.cmd"));
        assert_eq!(new_tab(&tab, true)[1], "wincast-admin");
        assert_eq!(command_line(&["a\"b".to_string(), String::new()]), "\"a\\\"b\" \"\"");
    }
}
