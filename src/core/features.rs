use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::*;

use crate::core::{ActionProvider, ItemHandler, Kind, Launcher, Page};

type Start = Box<dyn FnOnce(&mut Launcher, &mut Context<Launcher>)>;

#[derive(Default)]
pub struct Features {
    pub pages: Vec<Rc<dyn Page>>,
    pub handlers: HashMap<Kind, Rc<dyn ItemHandler>>,
    pub actions: Vec<Rc<dyn ActionProvider>>,
    pub starts: Vec<Start>,
    pub tab_command: Option<&'static str>,
}

impl Features {
    pub fn page(&mut self, page: impl Page + 'static) {
        self.pages.push(Rc::new(page));
    }

    pub fn handler(&mut self, kind: Kind, handler: impl ItemHandler + 'static) {
        self.handlers.insert(kind, Rc::new(handler));
    }

    pub fn actions(&mut self, provider: impl ActionProvider + 'static) {
        self.actions.push(Rc::new(provider));
    }

    pub fn on_start(&mut self, start: impl FnOnce(&mut Launcher, &mut Context<Launcher>) + 'static) {
        self.starts.push(Box::new(start));
    }
}
