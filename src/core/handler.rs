use std::path::Path;
use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Item, Launcher};

const SHOW_FILE: &str = if cfg!(windows) { "Show in Explorer" } else { "Show in File Manager" };

type RunAction = Rc<dyn Fn(&mut Launcher, &mut Window, &mut Context<Launcher>)>;

#[derive(Clone)]
pub struct Action {
    pub name: &'static str,
    pub icon: &'static str,
    pub is_destructive: bool,
    pub run: RunAction,
}

impl Action {
    pub fn new(
        name: &'static str,
        icon: &'static str,
        run: impl Fn(&mut Launcher, &mut Window, &mut Context<Launcher>) + 'static,
    ) -> Self {
        Action { name, icon, is_destructive: false, run: Rc::new(run) }
    }

    pub fn destructive(mut self) -> Self {
        self.is_destructive = true;
        self
    }

    pub fn show_in_explorer(path: &Path) -> Self {
        let path = path.to_path_buf();
        Self::new(SHOW_FILE, "folder-open", move |launcher, window, cx| {
            cx.reveal_path(&path);
            launcher.hide(window);
        })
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
