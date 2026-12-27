use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Icon, Item, Kind, Launcher, Shared, Trailing};
use crate::storage::Settings;

pub const EXTRAS: &str = "Extras";

const SECTIONS: [&str; 7] = ["General", "Appearance", "Launcher", EXTRAS, "File Search", "Clipboard & Emoji", "Files"];
const ON_OFF: [&str; 2] = ["On", "Off"];

type Changed = Rc<dyn Fn(&str, &mut Launcher, &mut Context<Launcher>) -> Result<(), String>>;
type Value = Rc<dyn Fn() -> String>;
type Run = Rc<dyn Fn(&mut Launcher, &mut Context<Launcher>) -> Result<Option<String>, String>>;

#[derive(Clone)]
enum Behavior {
    Choice { choices: Vec<&'static str>, default: &'static str, changed: Option<Changed> },
    Action(Run),
    Page(Value),
}

#[derive(Clone)]
pub struct Setting {
    pub section: &'static str,
    pub name: &'static str,
    icon: Icon,
    explanation: &'static str,
    behavior: Behavior,
}

impl Setting {
    pub fn choice(section: &'static str, name: &'static str, icon: Icon, choices: &[&'static str]) -> Self {
        let behavior = Behavior::Choice { choices: choices.to_vec(), default: choices[0], changed: None };
        Self::new(section, name, icon, behavior)
    }

    pub fn switch(section: &'static str, name: &'static str, icon: Icon) -> Self {
        Self::choice(section, name, icon, &ON_OFF)
    }

    pub fn action(
        section: &'static str,
        name: &'static str,
        icon: Icon,
        run: impl Fn(&mut Launcher, &mut Context<Launcher>) -> Result<Option<String>, String> + 'static,
    ) -> Self {
        Self::new(section, name, icon, Behavior::Action(Rc::new(run)))
    }

    pub fn page(section: &'static str, name: &'static str, icon: Icon, value: impl Fn() -> String + 'static) -> Self {
        Self::new(section, name, icon, Behavior::Page(Rc::new(value)))
    }

    fn new(section: &'static str, name: &'static str, icon: Icon, behavior: Behavior) -> Self {
        Setting { section, name, icon, explanation: "", behavior }
    }

    pub fn explain(mut self, explanation: &'static str) -> Self {
        self.explanation = explanation;
        self
    }

    pub fn is_page(&self) -> bool {
        matches!(self.behavior, Behavior::Page(_))
    }

    pub fn off(mut self) -> Self {
        if let Behavior::Choice { default, .. } = &mut self.behavior {
            *default = "Off";
        }
        self
    }

    pub fn on_change(
        mut self,
        run: impl Fn(&str, &mut Launcher, &mut Context<Launcher>) -> Result<(), String> + 'static,
    ) -> Self {
        if let Behavior::Choice { changed, .. } = &mut self.behavior {
            *changed = Some(Rc::new(run));
        }
        self
    }

    pub fn change(
        &self,
        is_forward: bool,
        launcher: &mut Launcher,
        cx: &mut Context<Launcher>,
    ) -> Result<Option<String>, String> {
        match &self.behavior {
            Behavior::Action(run) => run(launcher, cx),
            Behavior::Page(_) => Ok(None),
            Behavior::Choice { choices, default, changed } => {
                let settings = launcher.services.settings.clone();
                let old = settings.borrow().get(self.name, default).to_string();
                let at = choices.iter().position(|choice| *choice == old).unwrap_or(0);
                let step = if is_forward { 1 } else { choices.len() - 1 };
                let new = choices[(at + step) % choices.len()];
                settings.borrow_mut().set(self.name, new);
                let result = changed.as_ref().map_or(Ok(()), |changed| changed(new, launcher, cx));
                if result.is_err() {
                    settings.borrow_mut().set(self.name, &old);
                }
                result.map(|()| None)
            }
        }
    }

    pub fn is_choice(&self) -> bool {
        matches!(self.behavior, Behavior::Choice { .. })
    }

    pub fn row(&self, settings: &Settings) -> Item {
        let mut row = Item::new(Kind::Setting, self.name, "");
        row.section = self.section;
        row.icon = self.icon;
        row.explanation = self.explanation;
        row.trailing = match &self.behavior {
            Behavior::Action(_) => Trailing::Open,
            Behavior::Page(value) => {
                row.description = value();
                Trailing::Open
            }
            Behavior::Choice { choices, default, .. } => {
                row.description = settings.get(self.name, default).to_string();
                if *choices == ON_OFF { Trailing::Switch(row.description == "On") } else { Trailing::Choice }
            }
        };
        row
    }
}

pub trait SettingRows {
    fn rows(&self, query: &str) -> Vec<Item>;
}

pub struct SettingList {
    values: Shared<Settings>,
    list: Vec<Setting>,
    more: Vec<Rc<dyn SettingRows>>,
}

impl SettingList {
    pub fn new(values: Shared<Settings>) -> Self {
        SettingList { values, list: Vec::new(), more: Vec::new() }
    }

    pub fn add(&mut self, setting: Setting) {
        if matches!(setting.behavior, Behavior::Choice { default: "Off", .. }) {
            self.values.borrow_mut().turn_off_at_first(setting.name);
        }
        self.list.push(setting);
        self.list.sort_by_key(|setting| SECTIONS.iter().position(|section| *section == setting.section));
    }

    pub fn add_rows(&mut self, rows: impl SettingRows + 'static) {
        self.more.push(Rc::new(rows));
    }

    pub fn choices(&self) -> Vec<Setting> {
        self.list.iter().filter(|setting| setting.is_choice()).cloned().collect()
    }

    pub fn extras(&self) -> Vec<Setting> {
        self.list.iter().filter(|setting| setting.section == EXTRAS && setting.is_choice()).cloned().collect()
    }

    pub fn get(&self, name: &str) -> Option<Setting> {
        self.list.iter().find(|setting| setting.name == name).cloned()
    }

    pub fn rows(&self, query: &str) -> Vec<Item> {
        let query = query.trim().to_lowercase();
        let values = self.values.borrow();
        let found = self
            .list
            .iter()
            .filter(|setting| format!("{} {}", setting.section, setting.name).to_lowercase().contains(&query));
        let mut rows: Vec<Item> = found.map(|setting| setting.row(&values)).collect();
        rows.extend(self.more.iter().flat_map(|more| more.rows(&query)));
        rows
    }
}
