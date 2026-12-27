use std::path::{Path, PathBuf};

use crate::platform::terminal::Tab;
use crate::platform::text::{powershell_quoted, shell_quoted};

const WINDOW: &str = "wincast";
const ADMIN_WINDOW: &str = "wincast-admin";
const LONGEST_TITLE: usize = 40;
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
    if command.is_empty() {
        return Ok(Vec::new());
    }
    let line = powershell_quoted(&format!("PS {}> {command}", folder.display()));
    let file = save(file, "txt", format!("Write-Host {line}\r\n{command}\r\n"))?;
    let read = format!("Get-Content -Raw -Encoding UTF8 -LiteralPath {}", powershell_quoted(&file.to_string_lossy()));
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
    let line = shell_quoted(&format!("$ {command}"));
    let start = format!("printf '%s\\n' {line}\nhistory -s -- {}\n{command}\n", shell_quoted(command));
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

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{cmd, command_line, git_bash, new_tab, powershell, wsl};
    use crate::platform::terminal::Tab;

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
