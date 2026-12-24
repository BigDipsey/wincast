use std::rc::Rc;

use crate::core::Item;

pub trait ItemSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item));

    fn bonus(&self) -> i32 {
        60
    }

    fn allows_hotkeys(&self) -> bool {
        true
    }
}

pub trait AnswerSource {
    fn answer(&self, query: &str) -> Option<Item>;
}

#[derive(Default)]
pub struct Catalog {
    sources: Vec<Rc<dyn ItemSource>>,
    answers: Vec<Rc<dyn AnswerSource>>,
}

impl Catalog {
    pub fn add(&mut self, source: impl ItemSource + 'static) {
        self.sources.push(Rc::new(source));
    }

    pub fn add_answers(&mut self, answers: impl AnswerSource + 'static) {
        self.answers.push(Rc::new(answers));
    }

    pub fn visit(&self, visit: &mut dyn FnMut(&Item, i32)) {
        for source in &self.sources {
            source.visit(&mut |item| visit(item, source.bonus()));
        }
    }

    pub fn visit_with_hotkeys(&self, visit: &mut dyn FnMut(&Item)) {
        self.sources.iter().filter(|source| source.allows_hotkeys()).for_each(|source| source.visit(visit));
    }

    pub fn find_by_name(&self, name: &str) -> Option<Item> {
        let key = name.to_lowercase();
        let mut found = None;
        self.visit_with_hotkeys(&mut |item| {
            if found.is_none() && item.key == key {
                found = Some(item.clone());
            }
        });
        found
    }

    pub fn answers(&self, query: &str) -> Vec<Item> {
        self.answers.iter().filter_map(|source| source.answer(query)).collect()
    }
}
