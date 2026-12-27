use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Icon, Launcher, Shared};
use crate::storage::Settings;

pub const SETTINGS: &str = "WinCast Settings";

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

#[derive(PartialEq, Debug)]
pub enum SettingState {
    Switch(bool),
    Choice { choices: Vec<&'static str>, current: String },
    Action(&'static str),
    Page(String),
}

#[derive(Clone)]
pub struct Setting {
    pub section: &'static str,
    pub name: &'static str,
    pub icon: Icon,
    pub explanation: &'static str,
    pub is_main: bool,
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
        Setting { section, name, icon, explanation: "", is_main: false, behavior }
    }

    pub fn explain(mut self, explanation: &'static str) -> Self {
        self.explanation = explanation;
        self
    }

    pub fn main(mut self) -> Self {
        self.is_main = true;
        self
    }

    pub fn off(mut self) -> Self {
        if let Behavior::Choice { default, .. } = &mut self.behavior {
            *default = "Off";
        }
        self
    }

    fn is_off_at_first(&self) -> bool {
        matches!(self.behavior, Behavior::Choice { default: "Off", .. })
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

    pub fn state(&self, settings: &Settings) -> SettingState {
        match &self.behavior {
            Behavior::Action(_) => SettingState::Action(self.name.split(' ').next().unwrap_or(self.name)),
            Behavior::Page(value) => SettingState::Page(value()),
            Behavior::Choice { choices, default, .. } => {
                let current = settings.get(self.name, default);
                if *choices == ON_OFF {
                    SettingState::Switch(current == "On")
                } else {
                    SettingState::Choice { choices: choices.clone(), current: current.to_string() }
                }
            }
        }
    }

    pub fn set(
        &self,
        value: &str,
        launcher: &mut Launcher,
        cx: &mut Context<Launcher>,
    ) -> Result<Option<String>, String> {
        match &self.behavior {
            Behavior::Action(run) => run(launcher, cx),
            Behavior::Page(_) => Ok(None),
            Behavior::Choice { default, changed, .. } => {
                let settings = launcher.services.settings.clone();
                let old = settings.borrow().get(self.name, default).to_string();
                if old == value {
                    return Ok(None);
                }
                settings.borrow_mut().set(self.name, value);
                let result = changed.as_ref().map_or(Ok(()), |changed| changed(value, launcher, cx));
                if result.is_err() {
                    settings.borrow_mut().set(self.name, &old);
                }
                result.map(|()| None)
            }
        }
    }
}

pub struct SettingList {
    values: Shared<Settings>,
    list: Vec<Setting>,
}

impl SettingList {
    pub fn new(values: Shared<Settings>) -> Self {
        SettingList { values, list: Vec::new() }
    }

    pub fn add(&mut self, setting: Setting) {
        if setting.is_off_at_first() {
            self.values.borrow_mut().turn_off_at_first(setting.name);
        }
        self.list.push(setting);
    }

    pub fn all(&self) -> &[Setting] {
        &self.list
    }

    pub fn extras(&self) -> Vec<Setting> {
        self.list.iter().filter(|setting| setting.is_main && setting.is_off_at_first()).cloned().collect()
    }
}
