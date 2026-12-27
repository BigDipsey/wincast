use std::collections::HashMap;
use std::path::Path;

use crate::platform::{Port, Process, ProcessId};

const WINDOWS: &str = ":\\windows\\";
const SYSTEM: [&str; 6] = ["system", "svchost", "lsass", "wininit", "services", "spoolsv"];

#[derive(Clone)]
pub struct Group {
    pub main: Process,
    pub ids: Vec<ProcessId>,
    pub memory: u64,
    pub cpu: f32,
    pub ports: Vec<u16>,
}

impl Group {
    pub fn is_system(&self) -> bool {
        let path = self.main.path.as_deref().map(|path| path.to_string_lossy().to_lowercase());
        let is_in_windows = path.is_some_and(|path| path.contains(WINDOWS));
        is_in_windows || SYSTEM.iter().any(|name| self.main.name.eq_ignore_ascii_case(name))
    }

    pub fn about(&self) -> String {
        let count = if self.ids.len() > 1 { format!("{} processes", self.ids.len()) } else { String::new() };
        join([self.script().unwrap_or_default(), count])
    }

    fn script(&self) -> Option<String> {
        let script = self.main.command.get(1).filter(|word| !word.starts_with(['-', ':']))?;
        let script = file_name(Path::new(script))?;
        let folder = self.main.folder.as_deref().and_then(file_name);
        Some(folder.map_or(script.clone(), |folder| format!("{script} in {folder}")))
    }
}

fn join<const COUNT: usize>(parts: [String; COUNT]) -> String {
    parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("  \u{b7}  ")
}

fn file_name(path: &Path) -> Option<String> {
    Some(path.file_name()?.to_string_lossy().into_owned())
}

pub fn group(processes: Vec<Process>, ports: &[Port]) -> Vec<Group> {
    let by_number: HashMap<u32, &Process> = processes.iter().map(|process| (process.id.number, process)).collect();
    let mut groups: HashMap<u32, Group> = HashMap::new();
    for process in &processes {
        let main = main_process(process, &by_number);
        let group = groups.entry(main.id.number).or_insert_with(|| Group {
            main: main.clone(),
            ids: Vec::new(),
            memory: 0,
            cpu: 0.,
            ports: Vec::new(),
        });
        group.ids.push(process.id);
        group.memory += process.memory;
        group.cpu += process.cpu;
        group.ports.extend(ports.iter().filter(|port| port.process == Some(process.id.number)).map(|port| port.number));
    }
    let mut groups: Vec<Group> = groups.into_values().collect();
    for group in &mut groups {
        group.ports.sort_unstable();
        group.ports.dedup();
    }
    groups
}

fn main_process<'a>(process: &'a Process, all: &HashMap<u32, &'a Process>) -> &'a Process {
    let mut main = process;
    while let Some(parent) = main.parent.and_then(|parent| all.get(&parent))
        && parent.name == main.name
        && parent.id.started <= main.id.started
        && parent.id != main.id
    {
        main = parent;
    }
    main
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(number: u32, parent: u32, name: &str, command: &[&str]) -> Process {
        Process {
            id: ProcessId { number, started: 10 + u64::from(number) },
            parent: Some(parent),
            name: name.to_string(),
            command: command.iter().map(|word| word.to_string()).collect(),
            path: None,
            folder: Some("/home/me/shop".into()),
            memory: 100,
            cpu: 1.5,
        }
    }

    #[test]
    fn puts_the_parts_of_a_program_together() {
        let all = vec![
            process(2, 1, "chrome", &["chrome"]),
            process(3, 2, "chrome", &["chrome", "--type=gpu"]),
            process(4, 3, "chrome", &["chrome", "--type=tab"]),
            process(5, 1, "node", &["node", "server.js"]),
            process(6, 5, "node", &["node", "/home/me/shop/worker.js"]),
            process(7, 1, "node", &["node", "/home/me/shop/vite.js"]),
        ];
        let ports = [Port { number: 3000, process: Some(6), is_public: false }];
        let mut groups = group(all, &ports);
        groups.sort_by_key(|group| group.main.id.number);
        let seen: Vec<_> = groups.iter().map(|group| (group.main.id.number, group.ids.len(), group.memory)).collect();
        assert_eq!(seen, [(2, 3, 300), (5, 2, 200), (7, 1, 100)]);
        assert_eq!(groups[0].about(), "3 processes");
        assert_eq!(groups[1].about(), "server.js in shop  \u{b7}  2 processes");
        assert_eq!(groups[2].about(), "vite.js in shop");
    }

    #[test]
    fn survives_a_number_that_was_used_again() {
        let mut young_parent = process(8, 9, "sh", &["sh"]);
        young_parent.id.started = 500;
        let groups = group(vec![young_parent, process(9, 8, "sh", &["sh"])], &[]);
        assert_eq!(groups.iter().map(|group| group.ids.len()).sum::<usize>(), 2);
    }
}
