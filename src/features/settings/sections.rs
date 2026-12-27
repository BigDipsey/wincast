use crate::core::{Icon, Item, Kind, Services, Setting, SettingState};
use crate::features::look::{LookOption, OPTIONS};
use crate::features::{hidden, hotkeys};
use crate::platform::LAUNCHER;
use crate::ui::theme::{BLUE, CYAN, GRAY, GREEN, INDIGO, ORANGE, PINK, PURPLE, RED, YELLOW};

pub const GENERAL: usize = 0;
pub const APPEARANCE: usize = 1;

const SYSTEM_SETTINGS: &str = if cfg!(windows) { "Windows Settings" } else { "System Settings" };
const COMMANDS: &str = "Commands";
const HIDDEN: &str = "Hidden Items";
const ABOUT: &str = "About";
const STYLE: [&str; 3] = ["Corners", "Border width", "Transparency"];

pub struct Section {
    pub name: &'static str,
    pub icon: Icon,
    pub group: &'static str,
    commands: &'static [&'static str],
}

const fn section(group: &'static str, name: &'static str, icon: Icon) -> Section {
    Section { name, icon, group, commands: &[] }
}

pub static SECTIONS: [Section; 21] = [
    section("", "General", ("settings-2", GRAY)),
    section("", "Appearance", ("palette", PINK)),
    section("Launcher", "Applications", ("layout-grid", CYAN)),
    section("Launcher", "System Actions", ("zap", ORANGE)),
    section("Launcher", SYSTEM_SETTINGS, ("settings", GRAY)),
    Section { commands: &["Search the Web"], ..section("Launcher", "Web Search", ("globe", BLUE)) },
    section("Launcher", "Calculator", ("calculator", GREEN)),
    section("Launcher", COMMANDS, ("terminal", GRAY)),
    section("Features", "Clipboard", ("clipboard-list", INDIGO)),
    section("Features", "File Search", ("file-search", BLUE)),
    section("Features", "System", ("activity", GREEN)),
    Section {
        commands: &["Search Emoji & Symbols"],
        ..section("Features", "Emoji", ("face-slightly-smiling", YELLOW))
    },
    section("Features", "Window Management", ("panel-left", CYAN)),
    section("Features", "Timers", ("timer", ORANGE)),
    section("Features", "Snippets", ("braces", RED)),
    section("Features", "Quicklinks", ("link", BLUE)),
    section("Features", "Scripts", ("scroll-text", GREEN)),
    section("Features", "Terminal", ("square-terminal", GRAY)),
    section("Features", "Developer Tools", ("code-xml", PURPLE)),
    section("Advanced", HIDDEN, ("eye-off", GRAY)),
    section("Advanced", ABOUT, ("info", GRAY)),
];

#[derive(Clone)]
pub enum Row {
    Title(&'static str),
    Empty(&'static str),
    Themes,
    Look(&'static LookOption),
    Main(Setting),
    Setting(Setting),
    Hotkey(Item),
    Hidden(Item),
    Version,
}

impl Row {
    pub fn can_be_selected(&self) -> bool {
        !matches!(self, Row::Title(_) | Row::Empty(_) | Row::Version)
    }

    pub fn can_be_off(&self) -> bool {
        matches!(self, Row::Setting(_) | Row::Hotkey(_))
    }

    fn fits(&self, query: &str) -> bool {
        let words = match self {
            Row::Title(_) | Row::Empty(_) | Row::Version => return false,
            Row::Themes => "theme design".to_string(),
            Row::Look(option) => option.name.to_lowercase(),
            Row::Main(setting) | Row::Setting(setting) => {
                format!("{} {}", setting.name, setting.explanation).to_lowercase()
            }
            Row::Hotkey(item) | Row::Hidden(item) => item.key.clone(),
        };
        words.contains(query)
    }
}

pub fn beside(section: usize, is_next: bool) -> usize {
    (section + if is_next { 1 } else { SECTIONS.len() - 1 }) % SECTIONS.len()
}

pub fn section_of(item: &str, services: &Services) -> usize {
    let mut found = None;
    services.catalog.borrow().visit_with_hotkeys(&mut |known| {
        if found.is_none() && known.name == item {
            found = Some(known.clone());
        }
    });
    let place = found.and_then(|item| SECTIONS.iter().position(|section| section.owns(&item, services)));
    place.unwrap_or(GENERAL)
}

impl Section {
    pub fn rows(&self, query: &str, services: &Services) -> Vec<Row> {
        match self.name {
            "General" => general(services),
            "Appearance" => appearance(services),
            HIDDEN => {
                let hidden: Vec<Row> = hidden::items(services).into_iter().map(Row::Hidden).collect();
                let help = "Nothing is hidden. Press Ctrl+K on an item in WinCast to hide it.";
                if hidden.is_empty() { vec![Row::Empty(help)] } else { hidden }
            }
            ABOUT => std::iter::once(Row::Version).chain(self.settings(services)).collect(),
            _ => self.feature(query, services),
        }
    }

    fn feature(&self, query: &str, services: &Services) -> Vec<Row> {
        let (main, others): (Vec<Row>, Vec<Row>) =
            self.settings(services).into_iter().partition(|row| matches!(row, Row::Main(_)));
        let commands = hotkeys::items(services, query, &|item| self.owns(item, services));
        let mut rows = main;
        for (title, part) in [("Options", others), ("Hotkeys", commands.into_iter().map(Row::Hotkey).collect())] {
            if !part.is_empty() {
                rows.push(Row::Title(title));
                rows.extend(part);
            }
        }
        rows
    }

    fn settings(&self, services: &Services) -> Vec<Row> {
        let list = services.setting_list.borrow();
        let own = list.all().iter().filter(|setting| setting.section == self.name).cloned();
        own.map(|setting| if setting.is_main { Row::Main(setting) } else { Row::Setting(setting) }).collect()
    }

    pub fn is_on(&self, services: &Services) -> bool {
        let settings = services.settings.borrow();
        let list = services.setting_list.borrow();
        let main = list.all().iter().find(|setting| setting.is_main && setting.section == self.name);
        main.is_none_or(|main| main.state(&settings) == SettingState::Switch(true))
    }

    fn owns(&self, item: &Item, services: &Services) -> bool {
        if item.name == LAUNCHER {
            return false;
        }
        match item.setting {
            Some(setting) => {
                let list = services.setting_list.borrow();
                list.all().iter().any(|main| main.is_main && main.section == self.name && main.name == setting)
            }
            None if self.name == COMMANDS => {
                let is_taken = SECTIONS.iter().any(|section| section.commands.contains(&item.name.as_str()));
                item.kind == Kind::Command && !is_taken
            }
            None => self.commands.contains(&item.name.as_str()),
        }
    }
}

fn general(services: &Services) -> Vec<Row> {
    let mut rows = vec![Row::Title("Open WinCast"), Row::Hotkey(hotkeys::launcher(services))];
    let list = services.setting_list.borrow();
    let (opening, rest): (Vec<&Setting>, Vec<&Setting>) = list
        .all()
        .iter()
        .filter(|setting| setting.section == "General")
        .partition(|setting| setting.name.starts_with("Open"));
    rows.extend(opening.into_iter().cloned().map(Row::Setting));
    rows.push(Row::Title("Behavior"));
    rows.extend(rest.into_iter().cloned().map(Row::Setting));
    rows
}

fn appearance(services: &Services) -> Vec<Row> {
    let is_style = |option: &&LookOption| STYLE.contains(&option.name);
    let is_color = |option: &&LookOption| option.is_color;
    let options = || OPTIONS[1..].iter();
    let mut rows = vec![Row::Title("Theme"), Row::Themes, Row::Title("Window")];
    rows.extend(options().filter(|option| !is_style(option) && !is_color(option)).map(Row::Look));
    rows.push(Row::Title("Style"));
    rows.extend(options().filter(is_style).map(Row::Look));
    rows.push(Row::Title("Colors"));
    rows.extend(options().filter(is_color).map(Row::Look));
    rows.push(Row::Title("File"));
    rows.extend(SECTIONS[APPEARANCE].settings(services));
    rows
}

pub fn found(query: &str, services: &Services) -> Vec<Row> {
    let mut rows = Vec::new();
    for section in &SECTIONS {
        let mut fitting = section.rows(query, services);
        fitting.retain(|row| row.fits(query));
        if !fitting.is_empty() {
            rows.push(Row::Title(section.name));
            rows.append(&mut fitting);
        }
    }
    if rows.is_empty() { vec![Row::Empty("No results")] } else { rows }
}

#[cfg(test)]
mod tests {
    use super::{APPEARANCE, GENERAL, SECTIONS, beside};

    #[test]
    fn goes_around_the_sections() {
        assert_eq!((SECTIONS[GENERAL].name, SECTIONS[APPEARANCE].name), ("General", "Appearance"));
        assert_eq!(beside(GENERAL, false), SECTIONS.len() - 1);
        assert_eq!(beside(SECTIONS.len() - 1, true), GENERAL);
    }

    #[test]
    fn keeps_groups_together() {
        let mut groups: Vec<&str> = SECTIONS.iter().map(|section| section.group).collect();
        groups.dedup();
        assert_eq!(groups, ["", "Launcher", "Features", "Advanced"]);
    }
}
