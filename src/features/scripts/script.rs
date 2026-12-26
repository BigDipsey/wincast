use std::io::Read;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::core::{Icon, Item, Kind};
use crate::platform::SCRIPT_ENDINGS;
use crate::storage;
use crate::ui::theme::*;

const COMMENTS: [&str; 5] = ["#", "//", "::", "rem ", "REM "];
const OWNERS: [&str; 2] = ["@wincast.", "@raycast."];
const HEAD: u64 = 4000;
const SILENT: [&str; 3] = ["silent", "compact", "inline"];

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Script {
    pub path: PathBuf,
    pub name: String,
    pub description: String,
    pub input: Option<String>,
    pub folder: Option<PathBuf>,
    pub is_silent: bool,
    pub needs_confirmation: bool,
}

pub fn folder() -> PathBuf {
    let folder = storage::folder().join("scripts");
    let _ = std::fs::create_dir_all(&folder);
    folder
}

pub fn all() -> Vec<Script> {
    let files = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|file| file.path());
    let mut scripts: Vec<Script> =
        files.filter(|path| is_script(path)).filter_map(|path| Script::read(&path)).collect();
    scripts.sort_by_key(|script| script.name.to_lowercase());
    scripts
}

fn is_script(path: &Path) -> bool {
    let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    SCRIPT_ENDINGS.contains(&ending.as_str())
}

impl Script {
    fn read(path: &Path) -> Option<Self> {
        let mut head = Vec::new();
        std::fs::File::open(path).ok()?.take(HEAD).read_to_end(&mut head).ok()?;
        Some(Self::parse(path, &String::from_utf8_lossy(&head)))
    }

    fn parse(path: &Path, head: &str) -> Self {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let mut script = Script { path: path.to_path_buf(), name: name_of(&stem), ..Script::default() };
        for (key, value) in head.lines().filter_map(option) {
            let is_yes = value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes");
            match key {
                "title" if !value.is_empty() => script.name = value.to_string(),
                "description" => script.description = value.to_string(),
                "mode" => script.is_silent = SILENT.contains(&value),
                "argument" => script.input = Some(value.to_string()),
                "argument1" => script.input = Some(placeholder(value)),
                "folder" | "currentDirectoryPath" => script.folder = Some(from_home(value)),
                "confirm" | "needsConfirmation" => script.needs_confirmation = is_yes,
                _ => {}
            }
        }
        script
    }

    pub fn item(&self, is_running: bool) -> Item {
        let mut item = Item::new(Kind::Script, self.name.clone(), self.path.clone());
        item.icon = self.icon();
        item.subtitle = if is_running { "Running".to_string() } else { self.description.clone() };
        item
    }

    fn icon(&self) -> Icon {
        let color = match self.path.extension().unwrap_or_default().to_string_lossy().as_ref() {
            "py" => YELLOW,
            "js" | "mjs" => ORANGE,
            "sh" | "bash" => GREEN,
            "rb" => RED,
            _ => BLUE,
        };
        ("square-terminal", color)
    }
}

fn option(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let text = COMMENTS.iter().find_map(|comment| line.strip_prefix(comment))?.trim_start();
    let text = OWNERS.iter().find_map(|owner| text.strip_prefix(owner))?;
    let (key, value) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    Some((key, value.trim()))
}

fn placeholder(value: &str) -> String {
    let value: Value = serde_json::from_str(value).unwrap_or_default();
    value["placeholder"].as_str().unwrap_or("Input").to_string()
}

fn from_home(folder: &str) -> PathBuf {
    match (folder.strip_prefix('~'), std::env::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest.trim_start_matches(['/', '\\'])),
        _ => PathBuf::from(folder),
    }
}

fn name_of(stem: &str) -> String {
    let name = stem.replace(['-', '_'], " ");
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_options() {
        let head = "#!/bin/sh\n# @wincast.title Deploy Shop\n# @wincast.mode silent\n# @wincast.argument Stage\n\
                    ## @wincast.confirm yes\necho '# @wincast.x'\n";
        let script = Script::parse(Path::new("/s/deploy.sh"), head);
        assert_eq!((script.name.as_str(), script.input.as_deref()), ("Deploy Shop", Some("Stage")));
        assert_eq!((script.is_silent, script.needs_confirmation), (true, false));
    }

    #[test]
    fn understands_scripts_for_raycast() {
        let head = "// @raycast.title Hi\n// @raycast.mode fullOutput\n// @raycast.needsConfirmation true\n\
                    // @raycast.argument1 { \"type\": \"text\", \"placeholder\": \"Name\" }\n";
        let script = Script::parse(Path::new("/s/hi.js"), head);
        assert_eq!((script.name.as_str(), script.input.as_deref()), ("Hi", Some("Name")));
        assert_eq!((script.is_silent, script.needs_confirmation), (false, true));
    }

    #[test]
    fn makes_a_name_from_the_file() {
        assert_eq!(Script::parse(Path::new("/s/clean_old-files.py"), "").name, "Clean old files");
    }
}
