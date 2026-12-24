use gpui_kit::*;

use crate::core::{Item, Launcher};

pub trait Page {
    fn name(&self) -> &'static str;

    fn placeholder(&self) -> &'static str;

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item>;

    fn title(&self) -> String {
        self.name().to_string()
    }

    fn prefix(&self) -> Option<&'static str> {
        None
    }

    fn empty_text(&self, _query: &str) -> &'static str {
        "No results"
    }

    fn follows_background_changes(&self) -> bool {
        true
    }
}
