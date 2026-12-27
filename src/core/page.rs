use std::path::PathBuf;

use gpui_kit::*;

use crate::core::{Icon, Item, Launcher, hex_color};

const LONGEST_PREVIEW: usize = 3000;

pub enum PreviewContent {
    Text(String),
    Color(u32),
    Picture { path: PathBuf, is_video: bool },
    Loading,
    Nothing(Icon),
}

impl PreviewContent {
    pub fn of_text(text: &str) -> Self {
        match hex_color(text) {
            Some(color) => PreviewContent::Color(color),
            None => PreviewContent::Text(text.chars().take(LONGEST_PREVIEW).collect()),
        }
    }
}

pub struct Preview {
    pub content: PreviewContent,
    pub facts: Vec<(&'static str, String)>,
}

pub struct Fact {
    pub name: &'static str,
    pub value: String,
    pub is_chosen: Option<bool>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Layout {
    List,
    Grid,
}

pub trait Page {
    fn name(&self) -> &'static str;

    fn placeholder(&self) -> &'static str;

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item>;

    fn parent(&self) -> Option<&'static str> {
        None
    }

    fn title(&self) -> String {
        self.name().to_string()
    }

    fn setting(&self) -> Option<&'static str> {
        None
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &[]
    }

    fn empty_text(&self, _query: &str) -> &'static str {
        "No results"
    }

    fn preview(&self, _item: &Item, _cx: &mut Context<Launcher>) -> Option<Preview> {
        None
    }

    fn facts(&self) -> Vec<Fact> {
        Vec::new()
    }

    fn choose(&self, _fact: &'static str, _: &mut Launcher, _: &mut Context<Launcher>) {}

    fn key(&self, _: &Keystroke, _: &mut Launcher, _: &mut Window, _: &mut Context<Launcher>) -> bool {
        false
    }

    fn leave(&self, _cx: &mut Context<Launcher>) {}

    fn layout(&self) -> Layout {
        Layout::List
    }

    fn follows_background_changes(&self) -> bool {
        true
    }
}
