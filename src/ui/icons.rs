use std::collections::HashMap;
use std::path::PathBuf;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::core::Item;
use crate::platform::IconFile;
use crate::ui::theme::*;

#[derive(Default)]
pub struct Icons(HashMap<PathBuf, Option<PathBuf>>);

impl Icons {
    pub fn missing(&mut self, items: &[Item]) -> Vec<PathBuf> {
        let mut missing = Vec::new();
        for item in items.iter().filter(|item| item.has_file_icon) {
            if !self.0.contains_key(&item.path) {
                self.0.insert(item.path.clone(), None);
                missing.push(item.path.clone());
            }
        }
        missing
    }

    pub fn add(&mut self, icons: Vec<IconFile>) {
        self.0.extend(icons);
    }

    pub fn show(&self, item: &Item, size: f32) -> Div {
        let square = div().flex_shrink_0().size(px(size));
        if let Some(Some(png)) = self.0.get(&item.path) {
            return square.child(img(png.clone()).size(px(size)));
        }
        match item.swatch {
            Some(color) => square.rounded(px(size * 0.24)).border_1().border_color(rgba(theme().line)).bg(rgba(color)),
            None => tile(item.icon, size),
        }
    }
}
