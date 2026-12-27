use gpui_kit::{Context, Keystroke, Window};

use super::console::Console;
use super::{ICON, page};
use crate::core::{Item, ItemHandler, Kind, Launcher, Page, Trailing};
use crate::platform::Shell;

pub const NAME: &str = "Shell";

pub struct ShellPage(pub Console);

impl Page for ShellPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn placeholder(&self) -> &'static str {
        "Choose a shell..."
    }

    fn parent(&self) -> Option<&'static str> {
        Some(page::NAME)
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let query = query.trim().to_lowercase();
        let is_wanted = |shell: &&Shell| {
            let mut words = shell.name.split(' ').chain(shell.keywords.iter().copied());
            shell.name.to_lowercase().starts_with(&query) || words.any(|word| word.to_lowercase().starts_with(&query))
        };
        let current = self.0.shell().name;
        let rows = self.0.shells.iter().filter(is_wanted).map(|shell| Item {
            icon: ICON,
            description: if shell.name == current { "Current" } else { "" }.to_string(),
            trailing: Trailing::Text,
            can_have_hotkey: false,
            ..Item::new(Kind::Shell, shell.name, shell.name)
        });
        rows.collect()
    }

    fn key(
        &self,
        stroke: &Keystroke,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) -> bool {
        let is_empty = launcher.query(cx).is_empty();
        match stroke.key.as_str() {
            "tab" => launcher.select(!stroke.modifiers.shift, cx),
            "escape" => go_back(&self.0, launcher, window, cx),
            "backspace" if is_empty => go_back(&self.0, launcher, window, cx),
            _ => return false,
        }
        true
    }
}

fn go_back(console: &Console, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
    let draft = console.draft.take();
    launcher.go_to(page::NAME, draft, window, cx);
}

pub struct ShellHandler(pub Console);

impl ItemHandler for ShellHandler {
    fn primary(&self) -> &'static str {
        "Use Shell"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        self.0.choose(&item.name);
        go_back(&self.0, launcher, window, cx);
    }
}
