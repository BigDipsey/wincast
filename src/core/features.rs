use std::rc::Rc;

use gpui_kit::*;

use crate::core::{Launcher, Page};

type Start = Box<dyn FnOnce(&mut Launcher, &mut Context<Launcher>)>;

#[derive(Default)]
pub struct Features {
    pub pages: Vec<Rc<dyn Page>>,
    pub starts: Vec<Start>,
}

impl Features {
    pub fn page(&mut self, page: impl Page + 'static) {
        self.pages.push(Rc::new(page));
    }

    pub fn on_start(&mut self, start: impl FnOnce(&mut Launcher, &mut Context<Launcher>) + 'static) {
        self.starts.push(Box::new(start));
    }
}
