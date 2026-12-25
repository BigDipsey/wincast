mod rows;
mod screen;

use std::rc::Rc;

use crate::core::{Command, Services};
use crate::ui::theme::PINK;
use screen::Setup;

pub const NAME: &str = "Set Up WinCast";
const DONE: &str = "Setup";

pub fn add(services: &Services) {
    let words = "einrichten installieren welcome wizard assistent";
    let all = services.clone();
    let command = Command::new(NAME, ("sliders-horizontal", PINK), words, move |_, launcher, _, cx| {
        all.settings.borrow_mut().set(DONE, "Done");
        launcher.show_screen(Rc::new(Setup::new(all.clone())), cx);
    });
    services.commands.borrow_mut().add(command.not_suggested());
}
