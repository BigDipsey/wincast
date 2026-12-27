use std::io::Result as Saved;
use std::path::{Path, PathBuf};

use super::apps::{is_installed, start_program};
use crate::platform::find_program;
use crate::platform::terminal::{Shell, Tab, quoted};

const TERMINALS: [(&str, &[&str]); 9] = [
    ("ptyxis", &["--tab", "--"]),
    ("gnome-terminal", &["--tab", "--"]),
    ("konsole", &["--new-tab", "-e"]),
    ("xfce4-terminal", &["--tab", "-x"]),
    ("kitty", &[]),
    ("alacritty", &["-e"]),
    ("foot", &[]),
    ("xdg-terminal-exec", &[]),
    ("xterm", &["-e"]),
];
const SPECIAL: [char; 7] = ['|', '&', ';', '<', '>', '$', '`'];

pub fn installed_shells() -> Vec<Shell> {
    let shell = |name, keywords, program: &str, prepare| {
        find_program(program).map(|program| Shell { name, keywords, program, prepare })
    };
    let shells = [
        shell("Bash", &["bash"], "bash", bash as fn(&str, &Path, &Path) -> Saved<Vec<String>>),
        shell("Zsh", &["zsh"], "zsh", zsh),
        shell("Fish", &["fish"], "fish", fish),
    ];
    let mut shells: Vec<Shell> = shells.into_iter().flatten().collect();
    let own = std::env::var_os("SHELL").map(PathBuf::from).unwrap_or_default();
    shells.sort_by_key(|shell| shell.program.file_name() != own.file_name());
    shells
}

fn script(command: &str, folder: &Path, history: &str) -> String {
    let folder = quoted(&folder.to_string_lossy());
    let (line, text) = (quoted(&format!("$ {command}")), quoted(command));
    let history = history.replace("{}", &text);
    match command {
        "" => format!("cd -- {folder}\n"),
        command => format!("cd -- {folder}\nprintf '%s\\n' {line}\n{history}{command}\n"),
    }
}

fn bash(command: &str, folder: &Path, file: &Path) -> Saved<Vec<String>> {
    let file = file.with_extension("sh");
    let start = "[ -f /etc/bash.bashrc ] && . /etc/bash.bashrc\n[ -f ~/.bashrc ] && . ~/.bashrc\n";
    std::fs::write(&file, format!("{start}{}", script(command, folder, "history -s -- {}\n")))?;
    Ok(vec!["--init-file".to_string(), file.to_string_lossy().into_owned(), "-i".to_string()])
}

fn zsh(command: &str, folder: &Path, file: &Path) -> Saved<Vec<String>> {
    let file = file.with_extension("zsh");
    std::fs::write(&file, script(command, folder, "print -s -- {}\n"))?;
    let start = file.with_extension("start");
    std::fs::create_dir_all(&start)?;
    let own = std::env::var("ZDOTDIR").or_else(|_| std::env::var("HOME")).unwrap_or_default();
    let load = |name: &str| format!("ZDOTDIR={}\n[ -f \"$ZDOTDIR/{name}\" ] && . \"$ZDOTDIR/{name}\"\n", quoted(&own));
    let back = format!("ZDOTDIR={}\n", quoted(&start.to_string_lossy()));
    std::fs::write(start.join(".zshenv"), format!("{}{back}", load(".zshenv")))?;
    std::fs::write(start.join(".zshrc"), format!("{}. {}\n", load(".zshrc"), quoted(&file.to_string_lossy())))?;
    Ok(vec![format!("ZDOTDIR={}", start.display()), "-i".to_string()])
}

fn fish(command: &str, folder: &Path, file: &Path) -> Saved<Vec<String>> {
    let file = file.with_extension("fish");
    std::fs::write(&file, script(command, folder, ""))?;
    Ok(vec!["-C".to_string(), format!("source {}", quoted(&file.to_string_lossy()))])
}

pub fn admin_command(command: &str) -> String {
    match command {
        "" => "sudo -s".to_string(),
        command if command.contains(SPECIAL) => format!("sudo sh -c {}", quoted(command)),
        command => format!("sudo {command}"),
    }
}

pub fn open_tab(tab: &Tab, _: bool) -> Result<(), String> {
    let (terminal, options) = TERMINALS.iter().find(|(name, _)| is_installed(name)).ok_or("No terminal found")?;
    let mut arguments: Vec<String> = options.iter().map(|option| option.to_string()).collect();
    let (variables, rest): (Vec<_>, Vec<_>) =
        tab.arguments.iter().cloned().partition(|argument| argument.starts_with("ZDOTDIR="));
    if !variables.is_empty() {
        arguments.push("env".to_string());
    }
    arguments.extend(variables.into_iter().chain([tab.program.clone()]).chain(rest));
    start_program(terminal, &arguments, &tab.folder.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::admin_command;

    #[test]
    fn runs_the_whole_line_as_administrator() {
        assert_eq!(admin_command("apt update"), "sudo apt update");
        assert_eq!(admin_command("echo 'a' > /b"), "sudo sh -c 'echo '\\''a'\\'' > /b'");
        assert_eq!(admin_command(""), "sudo -s");
    }
}
