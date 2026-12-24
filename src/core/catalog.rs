use std::rc::Rc;

use crate::core::Item;

pub trait ItemSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item));

    fn bonus(&self) -> i32 {
        60
    }
}

#[derive(Default)]
pub struct Catalog {
    sources: Vec<Rc<dyn ItemSource>>,
}

impl Catalog {
    pub fn add(&mut self, source: impl ItemSource + 'static) {
        self.sources.push(Rc::new(source));
    }

    pub fn visit(&self, visit: &mut dyn FnMut(&Item, i32)) {
        for source in &self.sources {
            source.visit(&mut |item| visit(item, source.bonus()));
        }
    }
}
