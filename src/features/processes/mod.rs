mod ending;
mod group;
mod page;
mod watcher;

use crate::core::{Command, Features, Kind, Services, Setting};
use crate::ui::theme::BLUE;
use page::{ProcessHandler, SystemPage};
use watcher::Watcher;

const NAME: &str = "System";
const SETTING: &str = "System";
const HELP: &str =
    "Shows CPU, memory, open ports and programs on one page. Type port 3000 or kill node to end something.";
const WORDS: &str = "kill task manager prozesse processes beenden cpu ram memory port ports localhost usage auslastung \
                     hardware disk festplatte network netzwerk";

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page(NAME, ("activity", BLUE), WORDS, NAME);
    services.commands.borrow_mut().add(command.setting(SETTING).suggested());
    let setting = Setting::switch("Launcher", SETTING, ("activity", BLUE)).explain(HELP);
    services.setting_list.borrow_mut().add(setting);

    let watcher = Watcher::new(NAME);
    features.page(SystemPage { watcher: watcher.clone(), settings: services.settings.clone() });
    features.handler(Kind::Process, ProcessHandler(watcher));
}
