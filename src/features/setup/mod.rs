mod keys;
mod lessons;
mod rows;
mod screen;
mod tips;
mod tutorial;

use std::rc::Rc;

use crate::core::{Command, Services, Setting};
use crate::ui::theme::{GREEN, PINK};
use screen::{SETUP, Setup, TOUR};

pub const NAME: &str = "Set Up WinCast";
const TUTORIAL: &str = "Learn WinCast";
const DONE: &str = "Setup";

pub fn add(services: &Services) {
    let words = "einrichten installieren welcome wizard assistent";
    let all = services.clone();
    let command = Command::new(NAME, ("sliders-horizontal", PINK), words, move |_, launcher, window, cx| {
        all.settings.borrow_mut().set(DONE, "Done");
        launcher.show_screen(Rc::new(Setup::new(&SETUP, all.clone(), window, cx)), cx);
    });
    services.commands.borrow_mut().add(command);
    let again = Setting::action("About", "Show the setup again", ("sliders-horizontal", PINK), |launcher, cx| {
        launcher.run_soon(NAME, cx);
        Ok(None)
    });
    services.setting_list.borrow_mut().add(again);
    let words = "tutorial help hilfe lernen anleitung tasten shortcuts keys tour";
    let all = services.clone();
    let command = Command::new(TUTORIAL, ("graduation-cap", GREEN), words, move |_, launcher, window, cx| {
        launcher.show_screen(Rc::new(Setup::new(&TOUR, all.clone(), window, cx)), cx);
    });
    services.commands.borrow_mut().add(command);
}
