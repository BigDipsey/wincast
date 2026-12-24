use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Item, Launcher};

type RunAction = Rc<dyn Fn(&mut Launcher, &mut Window, &mut Context<Launcher>)>;

#[derive(Clone)]
pub struct Action {
    pub name: &'static str,
    pub icon: &'static str,
    pub run: RunAction,
}

impl Action {
    pub fn new(
        name: &'static str,
        icon: &'static str,
        run: impl Fn(&mut Launcher, &mut Window, &mut Context<Launcher>) + 'static,
    ) -> Self {
        Action { name, icon, run: Rc::new(run) }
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
}

pub trait ActionProvider {
    fn actions(&self, item: Option<&Item>) -> Vec<Action>;
}
