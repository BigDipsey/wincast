use std::cell::RefCell;
use std::rc::Rc;

use crate::core::Catalog;
use crate::storage::{Settings, Usage};

pub type Shared<T> = Rc<RefCell<T>>;

pub fn shared<T>(value: T) -> Shared<T> {
    Rc::new(RefCell::new(value))
}

#[derive(Clone)]
pub struct Services {
    pub settings: Shared<Settings>,
    pub usage: Shared<Usage>,
    pub catalog: Shared<Catalog>,
}

impl Services {
    pub fn load() -> Self {
        let settings = shared(Settings::load());
        Services { settings, usage: shared(Usage::load()), catalog: shared(Catalog::default()) }
    }
}
