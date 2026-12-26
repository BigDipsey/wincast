use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Icon, Item, ItemHandler, ItemSource, Kind, Launcher, Shared};

pub const FALLBACK: &str = "Use with...";

type RunCommand = Rc<dyn Fn(String, &mut Launcher, &mut Window, &mut Context<Launcher>)>;

#[derive(Clone)]
pub struct Command {
    pub item: Item,
    pub is_fallback: bool,
    pub is_suggested: bool,
    run: RunCommand,
}

impl Command {
    pub fn new(
        name: &str,
        icon: Icon,
        words: &'static str,
        run: impl Fn(String, &mut Launcher, &mut Window, &mut Context<Launcher>) + 'static,
    ) -> Self {
        let item = Item::builtin(Kind::Command, name, icon, words);
        Command { item, is_fallback: false, is_suggested: true, run: Rc::new(run) }
    }

    pub fn page(name: &str, icon: Icon, words: &'static str, page: &'static str) -> Self {
        Self::new(name, icon, words, move |text, launcher, window, cx| launcher.go_to(page, text, window, cx))
    }

    pub fn setting(mut self, setting: &'static str) -> Self {
        self.item.setting = Some(setting);
        self
    }

    pub fn shortcut(mut self, keys: &'static [&'static str]) -> Self {
        self.item.shortcut = keys;
        self
    }

    pub fn fallback(mut self) -> Self {
        self.is_fallback = true;
        self
    }

    pub fn not_suggested(mut self) -> Self {
        self.is_suggested = false;
        self
    }

    pub fn run(&self, text: String, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        (self.run)(text, launcher, window, cx);
    }
}

#[derive(Default)]
pub struct CommandList(Vec<Command>);

impl CommandList {
    pub fn add(&mut self, command: Command) {
        self.0.push(command);
    }

    pub fn all(&self) -> &[Command] {
        &self.0
    }

    pub fn get(&self, name: &str) -> Option<Command> {
        self.0.iter().find(|command| command.item.name == name).cloned()
    }
}

pub struct CommandSource(pub Shared<CommandList>);

impl ItemSource for CommandSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item)) {
        self.0.borrow().all().iter().for_each(|command| visit(&command.item));
    }
}

pub struct CommandHandler(pub Shared<CommandList>);

impl ItemHandler for CommandHandler {
    fn primary(&self) -> &'static str {
        "Open Command"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let command = self.0.borrow().get(&item.name);
        let text = if item.section == FALLBACK { launcher.query(cx) } else { String::new() };
        if let Some(command) = command {
            command.run(text, launcher, window, cx);
        }
    }
}
