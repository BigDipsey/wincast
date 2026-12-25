use std::path::PathBuf;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::storage::files;

const FILE: &str = "theme.json";

#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub background: String,
    pub opacity: f32,
    pub text: String,
    pub accent: String,
    pub selection: String,
    pub border: String,
    pub border_width: f32,
    pub corner_radius: f32,
    pub width: f32,
    pub height: f32,
    pub position: String,
    pub margin: f32,
    pub results: String,
}

impl Default for Look {
    fn default() -> Self {
        Look {
            background: "#19191b".to_string(),
            opacity: 0.95,
            text: "#f2f2f2".to_string(),
            accent: "#4c9dff".to_string(),
            selection: "#ffffff1a".to_string(),
            border: "#ffffff1f".to_string(),
            border_width: 1.,
            corner_radius: 26.,
            width: 750.,
            height: 475.,
            position: "center".to_string(),
            margin: 60.,
            results: "below".to_string(),
        }
    }
}

pub fn load_look() -> Result<Look, String> {
    match files::read(FILE) {
        Some(text) => serde_json::from_str(&text).map_err(|error| format!("{FILE}: {error}")),
        None => Ok(Look::default()),
    }
}

pub fn save_look(look: &Look) {
    files::write_json(FILE, look);
}

pub fn look_file() -> PathBuf {
    files::folder().join(FILE)
}

pub fn look_changed() -> Option<SystemTime> {
    std::fs::metadata(look_file()).ok()?.modified().ok()
}
