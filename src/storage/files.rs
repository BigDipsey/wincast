use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::platform::config_folder;

pub fn folder() -> PathBuf {
    let base = config_folder().unwrap_or_else(std::env::temp_dir);
    let folder = base.join("wincast");
    let _ = std::fs::create_dir_all(&folder);
    folder
}

pub fn read(file: &str) -> Option<String> {
    std::fs::read_to_string(folder().join(file)).ok()
}

pub fn write(file: &str, text: &str) {
    if let Err(error) = std::fs::write(folder().join(file), text) {
        eprintln!("could not save {file}: {error}");
    }
}

pub fn remove(file: &str) {
    let _ = std::fs::remove_file(folder().join(file));
}

pub fn read_json<T: DeserializeOwned + Default>(file: &str) -> Option<T> {
    let text = read(file)?;
    Some(serde_json::from_str(&text).unwrap_or_else(|error| {
        eprintln!("{file} is broken: {error}");
        write(&format!("{file}.broken"), &text);
        T::default()
    }))
}

pub fn write_json<T: Serialize>(file: &str, value: &T) {
    match serde_json::to_string_pretty(value) {
        Ok(text) => write(file, &text),
        Err(error) => eprintln!("could not save {file}: {error}"),
    }
}
