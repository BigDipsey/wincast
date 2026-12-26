use std::path::Path;
use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Item, Launcher, Question};

const SHOW_FILE: &str = if cfg!(windows) { "Show in Explorer" } else { "Show in File Manager" };

type RunAction = Rc<dyn Fn(&mut Launcher, &mut Window, &mut Context<Launcher>)>;

#[derive(Clone)]
pub struct Action {
    pub name: &'static str,
    pub icon: &'static str,
    pub is_destructive: bool,
    pub shortcut: &'static [&'static str],
    pub run: RunAction,
}

impl Action {
    pub fn new(
        name: &'static str,
        icon: &'static str,
        run: impl Fn(&mut Launcher, &mut Window, &mut Context<Launcher>) + 'static,
    ) -> Self {
        Action { name, icon, is_destructive: false, shortcut: &[], run: Rc::new(run) }
    }

    pub fn destructive(mut self) -> Self {
        self.is_destructive = true;
        self.shortcut(&["Ctrl", "Del"])
    }

    pub fn shortcut(mut self, keys: &'static [&'static str]) -> Self {
        self.shortcut = keys;
        self
    }

    pub fn show_in_explorer(path: &Path) -> Self {
        let path = path.to_path_buf();
        Self::new(SHOW_FILE, "folder-open", move |launcher, window, cx| {
            cx.reveal_path(&path);
            launcher.hide(window);
        })
    }

    pub fn delete_file(name: &'static str, item: &Item) -> Self {
        let item = item.clone();
        let delete = Self::new(name, "trash", move |launcher, _, cx| {
            let path = item.path.clone();
            let confirm = move |launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>| {
                let result = std::fs::remove_file(&path);
                launcher.reload(cx);
                if let Err(error) = result {
                    launcher.say(error.to_string(), cx);
                }
            };
            launcher.ask(Question::delete(&item, Rc::new(confirm)), cx);
        });
        delete.destructive()
    }

    pub fn copy(name: &'static str, text: impl Into<String>) -> Self {
        let text = text.into();
        Self::new(name, "copy", move |launcher, _, cx| launcher.copy(text.clone(), cx))
    }
}

pub trait ItemHandler {
    fn primary(&self) -> &'static str;

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>);

    fn actions(&self, _: &Item) -> Vec<Action> {
        Vec::new()
    }

    fn is_permanent(&self) -> bool {
        true
    }

    fn counts_usage(&self) -> bool {
        self.is_permanent()
    }
}

pub trait ActionProvider {
    fn actions(&self, item: Option<&Item>) -> Vec<Action>;
}
