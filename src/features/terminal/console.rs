use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui_kit::{Context, Window};

use super::completion::{complete, with_known};
use super::place::target_folder;
use crate::core::{Launcher, Shared, shared};
use crate::platform::{Shell, home_folder, installed_shells, open_terminal};
use crate::storage::{ShellCommand, TerminalState, folder, load_completions, load_terminal, save_terminal};

const MOST_RECENT: usize = 50;
const FILES: &str = "terminal";
const OLD: Duration = Duration::from_secs(7 * 24 * 60 * 60);

#[derive(Clone)]
pub struct Console {
    pub shells: Rc<Vec<Shell>>,
    pub draft: Shared<String>,
    state: Shared<TerminalState>,
    lists: Shared<Vec<(String, Vec<String>)>>,
}

impl Console {
    pub fn load() -> Self {
        Console {
            shells: Rc::new(installed_shells()),
            draft: shared(String::new()),
            state: shared(load_terminal()),
            lists: shared(with_known(load_completions())),
        }
    }

    pub fn reload_lists(&self) {
        *self.lists.borrow_mut() = with_known(load_completions());
    }

    pub fn complete(&self, text: &str) -> Vec<ShellCommand> {
        let lines = complete(text, &self.folder(), &home_folder(), &self.lists.borrow());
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
        last.unwrap_or_else(home_folder)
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
        if let Some(target) = target_folder(&command.command, &command.folder, &home_folder()) {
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
        launcher.finish_later(start, window, cx);
    }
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
