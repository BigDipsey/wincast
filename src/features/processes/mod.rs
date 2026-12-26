mod ending;
mod group;
mod port_page;
mod process_page;
mod watcher;

use crate::core::{Command, Features, Kind, Services, Setting};
use crate::ui::theme::{CYAN, GREEN};
use port_page::{PortHandler, PortPage};
use process_page::{BY_CPU, BY_MEMORY, ProcessHandler, ProcessPage};
use watcher::Watcher;

const SETTING: &str = "Processes and ports";
const HELP: &str = "Type kill or port and a space to see what runs and end it, for example port 3000.";
const ORDER: &str = "Sort processes by";

pub fn add(features: &mut Features, services: &Services) {
    let words = "kill task manager prozesse beenden cpu ram memory";
    let processes = Command::page("Show Processes", ("activity", GREEN), words, process_page::NAME);
    let ports = Command::page("Show Open Ports", ("network", CYAN), "port localhost offene ports", port_page::NAME);
    services.commands.borrow_mut().add(processes.setting(SETTING).not_suggested());
    services.commands.borrow_mut().add(ports.setting(SETTING).not_suggested());

    let mut settings = services.setting_list.borrow_mut();
    settings.add(Setting::switch("Launcher", SETTING, ("activity", GREEN)).explain(HELP));
    settings.add(Setting::choice("Launcher", ORDER, ("arrow-down-up", GREEN), &[BY_MEMORY, BY_CPU]));

    let watcher = Watcher::new(process_page::NAME);
    features.page(ProcessPage { watcher: watcher.clone(), settings: services.settings.clone() });
    features.handler(Kind::Process, ProcessHandler(watcher));
    let watcher = Watcher::new(port_page::NAME);
    features.page(PortPage(watcher.clone()));
    features.handler(Kind::Port, PortHandler(watcher));
}
