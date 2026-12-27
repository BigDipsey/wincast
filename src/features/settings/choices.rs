use crate::core::SettingState;
use crate::features::look::LookOption;
use crate::ui::color::read_color;
use crate::ui::theme::look;

use super::sections::Row;
use crate::core::Services;

pub const OWN: &str = "Own...";

#[derive(Clone, PartialEq, Debug)]
pub struct Choice {
    pub name: String,
    pub value: &'static str,
    pub color: Option<u32>,
}

pub struct Choices {
    pub all: Vec<Choice>,
    pub current: Option<usize>,
    pub label: String,
    pub color: Option<u32>,
}

pub fn of_look(option: &'static LookOption) -> Choices {
    let value = option.value(&look());
    let color = |value: &str| read_color(value).filter(|_| option.is_color);
    let known = option.choices.iter();
    let mut all: Vec<Choice> =
        known.map(|(name, value)| Choice { name: name.to_string(), value, color: color(value) }).collect();
    let current = all.iter().position(|choice| choice.value == value);
    let label = current.map_or(value.clone(), |at| all[at].name.clone());
    if option.can_be_typed() {
        all.push(Choice { name: OWN.to_string(), value: OWN, color: None });
    }
    Choices { color: color(&value), all, current, label }
}

pub fn of_row(row: &Row, services: &Services) -> Option<Choices> {
    match row {
        Row::Look(option) => Some(of_look(option)),
        Row::Setting(setting) => match setting.state(&services.settings.borrow()) {
            SettingState::Choice { choices, current } => {
                let all = choices.iter().map(|name| Choice { name: name.to_string(), value: name, color: None });
                Some(Choices {
                    all: all.collect(),
                    current: choices.iter().position(|name| *name == current),
                    label: current,
                    color: None,
                })
            }
            _ => None,
        },
        _ => None,
    }
}

impl Choices {
    pub fn beside(&self, is_next: bool) -> &'static str {
        let known = self.all.iter().filter(|choice| choice.value != OWN).count().max(1);
        let step = if is_next { 1 } else { known - 1 };
        self.all[self.current.map_or(0, |at| (at + step) % known)].value
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Choices, OWN};

    #[test]
    fn steps_over_own_values() {
        let choice = |value: &'static str| Choice { name: value.to_string(), value, color: None };
        let all = vec![choice("a"), choice("b"), choice(OWN)];
        let mut choices = Choices { all, current: Some(1), label: String::new(), color: None };
        assert_eq!((choices.beside(true), choices.beside(false)), ("a", "a"));
        choices.current = None;
        assert_eq!(choices.beside(true), "a");
    }
}
