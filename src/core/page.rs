use std::path::PathBuf;

use gpui_kit::*;

use crate::core::{Icon, Item, Launcher};

pub enum PreviewContent {
    Text(String),
    Picture { path: PathBuf, is_video: bool },
    Loading,
    Nothing(Icon),
}

pub struct Preview {
    pub content: PreviewContent,
    pub facts: Vec<(&'static str, String)>,
}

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

    fn preview(&self, _item: &Item, _cx: &mut Context<Launcher>) -> Option<Preview> {
        None
    }

    fn leave(&self, _cx: &mut Context<Launcher>) {}

    fn follows_background_changes(&self) -> bool {
        true
    }
}
