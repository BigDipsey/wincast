use std::path::PathBuf;

use crate::ui::theme::*;

pub type Icon = (&'static str, u32);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Command,
    App,
    Admin,
    File,
    Web,
    Calc,
    Clip,
    Emoji,
    Quicklink,
    Snippet,
    System,
    Page,
    Window,
    Process,
    Port,
    NewTimer,
    Timer,
    Tool,
    Script,
    ScriptInput,
    ShellCommand,
    Shell,
    Sound,
    Hidden,
    Setting,
    Look,
    Hotkey,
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
            Kind::App => ("Applications", "Application", ("app-window", GRAY)),
            Kind::Admin => ("Run as Administrator", "Administrator", ("shield", RED)),
            Kind::File => ("Files", "File", ("file-text", BLUE)),
            Kind::Web => ("Web", "Web", ("globe", BLUE)),
            Kind::Calc => ("Calculator", "", ("calculator", ORANGE)),
            Kind::Clip => ("Clipboard History", "", ("clipboard", GRAY)),
            Kind::Emoji => ("Emoji & Symbols", "", ("face-slightly-smiling", YELLOW)),
            Kind::Quicklink => ("Quicklinks", "Quicklink", ("link", BLUE)),
            Kind::Snippet => ("Snippets", "Snippet", ("braces", YELLOW)),
            Kind::System => ("System Actions", "System Action", ("settings", GRAY)),
            Kind::Page => ("System Settings", "System Setting", ("settings", GRAY)),
            Kind::Window => ("Window Management", "Window", ("app-window", CYAN)),
            Kind::Process => ("Processes", "Process", ("activity", GREEN)),
            Kind::Port => ("Open Ports", "Port", ("network", CYAN)),
            Kind::NewTimer => ("New Timer", "Timer", ("timer", ORANGE)),
            Kind::Timer => ("Running", "Timer", ("hourglass", GREEN)),
            Kind::Tool => ("Developer Tools", "", ("code-xml", CYAN)),
            Kind::Script => ("Scripts", "Script", ("square-terminal", BLUE)),
            Kind::ScriptInput => ("Run Script", "", ("play", GREEN)),
            Kind::ShellCommand => ("Run Command", "Command", ("square-terminal", GREEN)),
            Kind::Shell => ("Shells", "Shell", ("square-terminal", GREEN)),
            Kind::Sound => ("Sounds", "", ("music", ORANGE)),
            Kind::Hidden => ("Hidden", "", ("eye-off", GRAY)),
            Kind::Setting => ("Settings", "", ("settings", GRAY)),
            Kind::Look => ("Appearance", "", ("palette", PINK)),
            Kind::Hotkey => ("Hotkeys", "", ("keyboard", GRAY)),
        };
        KindInfo { section, label, icon }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Trailing {
    Label,
    Text,
    Value,
    Switch(bool),
    Choice,
    Open,
    Keys,
}

#[derive(Clone)]
pub struct Item {
    pub kind: Kind,
    pub name: String,
    pub path: PathBuf,
    pub description: String,
    pub subtitle: String,
    pub explanation: &'static str,
    pub shortcut: &'static [&'static str],
    pub section: &'static str,
    pub icon: Icon,
    pub words: &'static str,
    pub setting: Option<&'static str>,
    pub trailing: Trailing,
    pub has_file_icon: bool,
    pub is_card: bool,
    pub can_have_hotkey: bool,
    pub can_run_as_admin: bool,
    pub swatch: Option<u32>,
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
            subtitle: String::new(),
            explanation: "",
            shortcut: &[],
            section: info.section,
            icon: info.icon,
            words: "",
            setting: None,
            trailing: Trailing::Label,
            has_file_icon: false,
            is_card: false,
            can_have_hotkey: true,
            can_run_as_admin: false,
            swatch: None,
        }
    }

    pub fn builtin(kind: Kind, name: &str, icon: Icon, words: &'static str) -> Self {
        Item { icon, words, ..Item::new(kind, name, format!("wincast:{name}")) }
    }

    pub fn id(&self) -> String {
        self.path.to_string_lossy().into_owned()
    }
}
