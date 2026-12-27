use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui_kit::{Context, Window};

use super::completion::{complete, with_known};
use super::page::Cycle;
use crate::core::{Launcher, Shared, shared};
use crate::platform::{Shell, installed_shells, open_terminal};
use crate::storage::{ShellCommand, TerminalState, folder, load_completions, load_terminal, save_terminal};

const MOST_RECENT: usize = 50;
const FILES: &str = "terminal";
const OLD: Duration = Duration::from_secs(7 * 24 * 60 * 60);

#[derive(Clone)]
pub struct Console {
    pub shells: Rc<Vec<Shell>>,
    pub draft: Shared<String>,
    pub cycle: Shared<Option<Cycle>>,
    state: Shared<TerminalState>,
    lists: Shared<Vec<(String, Vec<String>)>>,
}

impl Console {
    pub fn load() -> Self {
        Console {
            shells: Rc::new(installed_shells()),
            draft: shared(String::new()),
            cycle: shared(None),
            state: shared(load_terminal()),
            lists: shared(with_known(load_completions())),
        }
    }

    pub fn reload_lists(&self) {
        *self.lists.borrow_mut() = with_known(load_completions());
    }

    pub fn complete(&self, text: &str) -> Vec<ShellCommand> {
        let lines = complete(text, &self.folder(), &home(), &self.lists.borrow());
        lines.iter().map(|line| self.command(line)).collect()
    }

    pub fn shell(&self) -> &Shell {
        self.find_shell(&self.state.borrow().shell).unwrap_or(&self.shells[0])
    }

    fn find_shell(&self, name: &str) -> Option<&Shell> {
        self.shells.iter().find(|shell| shell.name == name)
    }

    pub fn choose(&self, name: &str) {
        self.state.borrow_mut().shell = name.to_string();
        save_terminal(&self.state.borrow());
    }

    pub fn folder(&self) -> PathBuf {
        let last = self.state.borrow().folder.clone().filter(|folder| folder.is_dir());
        last.unwrap_or_else(home)
    }

    pub fn recent(&self) -> Vec<ShellCommand> {
        self.state.borrow().recent.clone()
    }

    pub fn forget(&self, command: &ShellCommand) {
        self.state.borrow_mut().recent.retain(|recent| recent != command);
        save_terminal(&self.state.borrow());
    }

    pub fn command(&self, text: &str) -> ShellCommand {
        ShellCommand { command: text.to_string(), shell: self.shell().name.to_string(), folder: self.folder() }
    }

    fn remember(&self, command: &ShellCommand) -> ShellCommand {
        let mut state = self.state.borrow_mut();
        let mut command = command.clone();
        if let Some(target) = target_folder(&command.command, &command.folder, &home()) {
            command = ShellCommand { command: String::new(), folder: target, ..command };
            state.folder = Some(command.folder.clone()).filter(|folder| folder.is_dir()).or(state.folder.take());
        } else if !command.command.is_empty() {
            state.recent.retain(|recent| *recent != command);
            state.recent.insert(0, command.clone());
            state.recent.truncate(MOST_RECENT);
        }
        save_terminal(&state);
        command
    }

    pub fn start(
        &self,
        command: &ShellCommand,
        is_admin: bool,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) {
        let Some(shell) = self.find_shell(&command.shell).cloned() else {
            return launcher.say(format!("{} is not installed", command.shell), cx);
        };
        let command = self.remember(command);
        let file = new_file();
        let start = move || open_terminal(&shell, &command.command, &command.folder, &file, is_admin);
        let starting = cx.background_executor().spawn(async move { start() });
        cx.spawn_in(window, async move |launcher, cx| {
            let result = starting.await;
            let _ = launcher.update_in(cx, |launcher, window, cx| launcher.finish(result, window, cx));
        })
        .detach();
    }
}

pub fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(std::env::temp_dir)
}

fn new_file() -> PathBuf {
    let files = folder().join(FILES);
    let _ = std::fs::create_dir_all(&files);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    files.join(now.as_millis().to_string())
}

pub fn remove_old_files() {
    let Ok(files) = std::fs::read_dir(folder().join(FILES)) else { return };
    for file in files.flatten() {
        let age = file.metadata().and_then(|data| data.modified()).ok().and_then(|time| time.elapsed().ok());
        if age.is_some_and(|age| age > OLD) {
            let path = file.path();
            let _ = if path.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
        }
    }
}

pub fn target_folder(command: &str, current: &Path, home: &Path) -> Option<PathBuf> {
    let rest = command.strip_prefix("cd").filter(|rest| rest.is_empty() || rest.starts_with(' '))?;
    if rest.contains(['&', ';', '|']) {
        return None;
    }
    let rest = rest.trim();
    let rest = rest.strip_prefix("/d ").unwrap_or(rest).trim().trim_matches(['"', '\'']);
    let path = match rest.strip_prefix('~') {
        Some(rest) => home.join(rest.trim_start_matches(['/', '\\'])),
        None if rest.is_empty() => home.to_path_buf(),
        None if rest.ends_with(':') => PathBuf::from(format!("{rest}\\")),
        None => current.join(rest),
    };
    let mut target = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => drop(target.pop()),
            Component::CurDir => {}
            part => target.push(part),
        }
    }
    Some(target)
}

pub fn short(folder: &Path, home: &Path) -> String {
    match folder.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => Path::new("~").join(rest).display().to_string(),
        Err(_) => folder.display().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{short, target_folder};

    #[test]
    fn follows_cd() {
        let target = |command| target_folder(command, Path::new("/home/me/code"), Path::new("/home/me"));
        let at = |path: &str| Some(PathBuf::from(path));
        assert_eq!((target("cd"), target("cd ~/docs")), (at("/home/me"), at("/home/me/docs")));
        assert_eq!(
            (target("cd ../a/./b"), target("cd \"my shop\"")),
            (at("/home/me/a/b"), at("/home/me/code/my shop"))
        );
        assert_eq!((target("cd /etc"), target("cd /d /etc")), (at("/etc"), at("/etc")));
        assert_eq!((target("cdk deploy"), target("cd shop && npm start")), (None, None));
    }

    #[test]
    fn shortens_the_home_folder() {
        let short = |folder| short(Path::new(folder), Path::new("/home/me"));
        assert_eq!([short("/home/me"), short("/home/me/a"), short("/etc")], ["~", "~/a", "/etc"].map(String::from));
    }
}
