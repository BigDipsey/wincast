use gpui_kit::{Context, Window};

use super::run::Runs;
use super::script::Script;
use crate::core::{Item, ItemHandler, Kind, Launcher, Page, Shared, Trailing};

pub const NAME: &str = "Script Input";

pub struct InputPage(pub Shared<Option<Script>>);

impl Page for InputPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn title(&self) -> String {
        self.0.borrow().as_ref().map(|script| script.name.clone()).unwrap_or_default()
    }

    fn placeholder(&self) -> &'static str {
        "Type the input for this script..."
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let script = self.0.borrow();
        let row = script.as_ref().map(|script| Item {
            subtitle: script.input.clone().unwrap_or_default(),
            description: query.trim().to_string(),
            trailing: Trailing::Text,
            can_have_hotkey: false,
            ..Item::new(Kind::ScriptInput, format!("Run {}", script.name), script.path.clone())
        });
        row.into_iter().collect()
    }
}

pub struct InputHandler {
    pub script: Shared<Option<Script>>,
    pub runs: Runs,
}

impl ItemHandler for InputHandler {
    fn primary(&self) -> &'static str {
        "Run Script"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some(script) = self.script.borrow().clone() else { return };
        launcher.go_to_start(window, cx);
        self.runs.open(&script, &item.description, launcher, window, cx);
    }
}
