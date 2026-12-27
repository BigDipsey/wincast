use gpui_kit::{Context, Window};

use super::options::{LookOption, OPTIONS};
use crate::core::{Item, ItemHandler, Kind, Launcher, Page};
use crate::storage::{Look, load_look, save_look};
use crate::ui::color::read_color;
use crate::ui::theme::{PINK, load_theme, look, theme};

const SETTINGS: &str = "Settings";

pub struct OptionPage(pub &'static LookOption);

impl Page for OptionPage {
    fn name(&self) -> &'static str {
        self.0.name
    }

    fn parent(&self) -> Option<&'static str> {
        Some(SETTINGS)
    }

    fn placeholder(&self) -> &'static str {
        self.0.hint
    }

    fn empty_text(&self, _: &str) -> &'static str {
        self.0.hint
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let words = query.trim().to_lowercase();
        let current = self.0.value(&look());
        let known = self.0.choices.iter().map(|(label, value)| (label.to_string(), value.to_string()));
        let mut choices: Vec<(String, String)> = known.collect();
        if choices.iter().all(|choice| choice.1 != current) && !current.is_empty() && self.0.name != OPTIONS[0].name {
            choices.insert(0, (current.clone(), current.clone()));
        }
        choices.retain(|(label, value)| label.to_lowercase().contains(&words) || value.contains(&words));
        if let Some(value) = self.0.typed(query).filter(|value| choices.iter().all(|choice| choice.1 != *value)) {
            choices.push((if value == current { value.clone() } else { format!("Use {value}") }, value));
        }
        choices.into_iter().map(|(label, value)| self.row(label, value, &current)).collect()
    }

    fn follows_background_changes(&self) -> bool {
        false
    }
}

impl OptionPage {
    fn row(&self, label: String, value: String, current: &str) -> Item {
        Item {
            section: self.0.name,
            subtitle: note(value == current, value == self.0.value(&Look::default())).to_string(),
            swatch: read_color(&value).filter(|_| self.0.is_color),
            icon: (self.0.icon, PINK),
            ..Item::new(Kind::Look, label, value)
        }
    }
}

fn note(is_current: bool, is_default: bool) -> &'static str {
    match (is_current, is_default) {
        (true, true) => "Current, default",
        (true, false) => "Current",
        (false, true) => "Default",
        (false, false) => "",
    }
}

pub fn apply(
    option: &LookOption,
    value: &str,
    launcher: &Launcher,
    window: &mut Window,
    cx: &mut Context<Launcher>,
) -> Result<(), String> {
    let old = theme();
    let result = load_look().and_then(|mut look| {
        option.change(&mut look, value);
        save_look(&look);
        load_theme(cx)
    });
    let new = theme();
    if (old.size(), old.spot) != (new.size(), new.spot) {
        launcher.show(window);
    }
    result
}

pub struct ChoiceHandler;

impl ItemHandler for ChoiceHandler {
    fn primary(&self) -> &'static str {
        "Use"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some(option) = OPTIONS.iter().find(|option| option.name == item.section) else { return };
        let result = apply(option, &item.id(), launcher, window, cx);
        launcher.refresh_and_select(|row| row.kind == Kind::Look && row.path == item.path, cx);
        if let Err(error) = result {
            launcher.say(error, cx);
        }
    }
}
