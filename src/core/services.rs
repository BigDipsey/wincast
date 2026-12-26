use std::cell::RefCell;
use std::rc::Rc;

use crate::core::{Catalog, CommandList, Item, SettingList};
use crate::platform::Hotkeys;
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
    pub commands: Shared<CommandList>,
    pub hotkeys: Shared<Hotkeys>,
    pub setting_list: Shared<SettingList>,
    pub secret: Shared<String>,
    pub news: Shared<Vec<Item>>,
}

impl Services {
    pub fn load() -> Self {
        let settings = shared(Settings::load());
        Services {
            setting_list: shared(SettingList::new(settings.clone())),
            settings,
            usage: shared(Usage::load()),
            catalog: shared(Catalog::default()),
            commands: shared(CommandList::default()),
            hotkeys: shared(Hotkeys::load()),
            secret: shared(String::new()),
            news: shared(Vec::new()),
        }
    }
}
