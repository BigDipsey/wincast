use serde::{Deserialize, Serialize};

use crate::storage::files;

const FILE: &str = "chats.json";

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Turn {
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub has_failed: bool,
}

#[derive(Serialize, Deserialize)]
pub struct SavedChat {
    pub changed: i64,
    pub turns: Vec<Turn>,
}

pub fn load_chats() -> Vec<SavedChat> {
    files::read_json(FILE).unwrap_or_default()
}

pub fn save_chats(chats: &[SavedChat]) {
    files::write_json(FILE, &chats);
}
