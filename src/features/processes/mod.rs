mod ending;
mod group;
mod port_page;
mod process_page;
mod watcher;

use gpui_kit::{Context, Window};

use crate::core::{Command, Features, Kind, Launcher, Services, Setting};
use crate::platform::ProcessReader;
use crate::ui::theme::{CYAN, GREEN};
use group::group;
use port_page::{PortHandler, PortPage};
pub use process_page::size;
use process_page::{BY_CPU, BY_MEMORY, ProcessHandler, ProcessPage};
use watcher::Watcher;

const SETTING: &str = "Processes and ports";
const HELP: &str = "Type kill or port and a space to see what runs and end it, for example port 3000.";
const ORDER: &str = "Sort processes by";

pub struct Program {
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
}

pub fn busiest(reader: &mut ProcessReader, count: usize) -> Vec<Program> {
    let mut groups = group(reader.read(), &[]);
    groups.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then_with(|| b.memory.cmp(&a.memory)));
    let program = |group: group::Group| Program { name: group.main.name, cpu: group.cpu, memory: group.memory };
    groups.into_iter().take(count).map(program).collect()
}

pub fn open_processes(launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
    launcher.go_to(process_page::NAME, String::new(), window, cx);
}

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
