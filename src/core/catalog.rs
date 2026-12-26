use std::rc::Rc;

use crate::core::{Item, Ranking};

pub trait ItemSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item));

    fn search(&self, ranking: &mut Ranking, is_wanted: &dyn Fn(&Item) -> bool) {
        self.visit(&mut |item| {
            if is_wanted(item) {
                ranking.offer(item, self.bonus());
            }
        });
    }

    fn bonus(&self) -> i32 {
        60
    }

    fn find(&self, id: &str) -> Option<Item> {
        let mut found = None;
        self.visit(&mut |item| {
            if found.is_none() && item.path.as_os_str() == id {
                found = Some(item.clone());
            }
        });
        found
    }

    fn allows_hotkeys(&self) -> bool {
        true
    }
}

pub trait AnswerSource {
    fn answers(&self, query: &str) -> Vec<Item>;
}

pub struct FixedItems(pub Vec<Item>);

impl ItemSource for FixedItems {
    fn visit(&self, visit: &mut dyn FnMut(&Item)) {
        self.0.iter().for_each(visit);
    }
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

    pub fn search(&self, ranking: &mut Ranking, is_wanted: &dyn Fn(&Item) -> bool) {
        self.sources.iter().for_each(|source| source.search(ranking, is_wanted));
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

    pub fn find_by_ids(&self, ids: &[String]) -> Vec<Item> {
        ids.iter().filter_map(|id| self.sources.iter().find_map(|source| source.find(id))).collect()
    }

    pub fn answers(&self, query: &str) -> Vec<Item> {
        self.answers.iter().flat_map(|source| source.answers(query)).collect()
    }
}
