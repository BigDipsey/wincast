use gpui_kit::*;

use crate::core::{Action, Launcher};

impl Launcher {
    pub fn toggle_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = if self.menu.is_some() { None } else { Some(0) };
        cx.notify();
    }

    pub fn actions(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        let mut permanent = None;
        let item = self.current();
        if let Some((item, handler)) = item.and_then(|item| Some((item, self.features.handlers.get(&item.kind)?))) {
            actions.push(Action::new(handler.primary(), "corner-down-left", |launcher, window, cx| {
                launcher.submit(window, cx)
            }));
            actions.extend(handler.actions(item));
            permanent = handler.is_permanent().then_some(item);
        }
        actions.extend(self.features.actions.iter().flat_map(|provider| provider.actions(permanent)));
        actions
    }

    pub fn run_action(&mut self, entry: usize, window: &mut Window, cx: &mut Context<Self>) {
        let action = self.actions().get(entry).cloned();
        self.menu = None;
        cx.notify();
        if let Some(action) = action {
            (action.run)(self, window, cx);
        }
    }
}
