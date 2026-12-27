use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::storage::files;

const FILE: &str = "terminal.json";

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct ShellCommand {
    pub command: String,
    pub shell: String,
    pub folder: PathBuf,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TerminalState {
    pub shell: String,
    pub folder: Option<PathBuf>,
    pub recent: Vec<ShellCommand>,
}

pub fn load_terminal() -> TerminalState {
    files::read_json(FILE).unwrap_or_default()
}

pub fn save_terminal(state: &TerminalState) {
    files::write_json(FILE, state);
}
