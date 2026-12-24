use std::path::PathBuf;

use crate::ui::theme::*;

pub type Icon = (&'static str, u32);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Command,
}

pub struct KindInfo {
    pub section: &'static str,
    pub label: &'static str,
    pub icon: Icon,
}

impl Kind {
    pub fn info(self) -> KindInfo {
        let (section, label, icon) = match self {
            Kind::Command => ("Commands", "Command", ("terminal", GRAY)),
        };
        KindInfo { section, label, icon }
    }
}

#[derive(Clone)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    pub path: PathBuf,
    pub description: String,
    pub section: &'static str,
    pub icon: Icon,
    pub words: &'static str,
    pub key: String,
}

impl Item {
    pub fn new(kind: Kind, name: impl Into<String>, path: impl Into<PathBuf>) -> Self {
        let (name, info) = (name.into(), kind.info());
        Item {
            kind,
            key: name.to_lowercase(),
            name,
            path: path.into(),
            description: String::new(),
            section: info.section,
            icon: info.icon,
            words: "",
        }
    }

    pub fn builtin(kind: Kind, name: &str, icon: Icon, words: &'static str) -> Self {
        Item { icon, words, ..Item::new(kind, name, format!("wincast:{name}")) }
    }
}
