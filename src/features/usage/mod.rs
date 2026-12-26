mod history;
mod screen;

use std::rc::Rc;

use crate::core::{Command, Services, Setting};
use crate::ui::theme::BLUE;
use screen::UsageScreen;

const NAME: &str = "System Usage";
const SETTING: &str = "System usage";
const HELP: &str =
    "Shows CPU, memory, network, disks and the busiest programs. WinCast only measures while you look at it.";
const WORDS: &str = "auslastung cpu ram memory stats usage monitor speicher netzwerk network disk festplatte uptime";

pub fn add(services: &Services) {
    let command = Command::new(NAME, ("gauge", BLUE), WORDS, |_, launcher, _, cx| {
        let screen = UsageScreen::new(cx);
        launcher.show_screen(Rc::new(screen), cx);
    });
    services.commands.borrow_mut().add(command.setting(SETTING));
    let setting = Setting::switch("Launcher", SETTING, ("gauge", BLUE)).explain(HELP);
    services.setting_list.borrow_mut().add(setting);
}
