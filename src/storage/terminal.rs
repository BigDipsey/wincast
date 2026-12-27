use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::storage::files;

const FILE: &str = "terminal.json";
const COMPLETIONS: &str = "completions.json";
const EXAMPLE: &str = "{\n  \"deploy\": [\"staging\", \"production\"]\n}\n";

pub type Completions = BTreeMap<String, Vec<String>>;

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

pub fn load_completions() -> Completions {
    files::read_json(COMPLETIONS).unwrap_or_default()
}

pub fn completions_file() -> PathBuf {
    if files::read(COMPLETIONS).is_none() {
        files::write(COMPLETIONS, EXAMPLE);
    }
    files::folder().join(COMPLETIONS)
}
