use serde::{Deserialize, Serialize};

use crate::storage::files;

const FILE: &str = "timers.json";

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Timer {
    pub name: String,
    pub end: i64,
    pub seconds: i64,
}

pub fn load_timers() -> Vec<Timer> {
    files::read_json(FILE).unwrap_or_default()
}

pub fn save_timers(timers: &[Timer]) {
    files::write_json(FILE, &timers);
}
