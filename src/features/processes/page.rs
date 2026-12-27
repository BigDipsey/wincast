use std::cmp::Ordering;

use gpui_kit::{Context, Keystroke, Window};

use super::ending::{actions, address, ask_to_end, open_in_browser};
use super::group::Group;
use super::watcher::{Snapshot, Watcher};
use super::{NAME, SETTING};
use crate::core::{Action, Fact, Item, ItemHandler, Kind, Launcher, Page, Shared, Trailing};
use crate::platform::DeviceUsage;
use crate::storage::Settings;

const ORDER: &str = "Sort processes by";
const BY_MEMORY: &str = "Memory";
const BY_CPU: &str = "CPU";
const PORTS: &str = "Open Ports";
const PROGRAMS: &str = "Programs";
const PROCESS: &str = "process:";
const PORT: &str = "port:";
const UNKNOWN: &str = "System or another user";
const NOT_YOURS: &str = "This port belongs to the system or another user";
const MOST_ROWS: usize = 100;
const MOST_PORTS: usize = 3;

pub struct SystemPage {
    pub watcher: Watcher,
    pub settings: Shared<Settings>,
}

impl SystemPage {
    fn is_by_cpu(&self) -> bool {
        self.settings.borrow().get(ORDER, BY_MEMORY) == BY_CPU
    }
}

impl Page for SystemPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &["kill ", "port "]
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn placeholder(&self) -> &'static str {
        "Search programs or ports..."
    }

    fn empty_text(&self, query: &str) -> &'static str {
        match port_in(query).parse::<u16>() {
            _ if self.watcher.seen().is_none() => "Looking at your device...",
            Ok(_) => "This port is free",
            Err(_) => "No results",
        }
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        self.watcher.start(cx);
        let seen = self.watcher.seen();
        seen.as_ref().map(|snapshot| rows(snapshot, query, self.is_by_cpu())).unwrap_or_default()
    }

    fn facts(&self) -> Vec<Fact> {
        let seen = self.watcher.seen();
        let usage = seen.as_ref().and_then(|snapshot| snapshot.usage.as_ref());
        usage.map(|usage| facts(usage, self.is_by_cpu())).unwrap_or_default()
    }

    fn choose(&self, fact: &'static str, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
        self.settings.borrow_mut().set(ORDER, fact);
        launcher.refresh(cx);
    }

    fn key(&self, stroke: &Keystroke, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) -> bool {
        let is_side = matches!(stroke.key.as_str(), "left" | "right") && !stroke.modifiers.modified();
        let is_used = is_side && launcher.query(cx).is_empty();
        if is_used {
            self.choose(if self.is_by_cpu() { BY_MEMORY } else { BY_CPU }, launcher, cx);
        }
        is_used
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        self.watcher.stop();
    }
}

fn facts(usage: &DeviceUsage, is_by_cpu: bool) -> Vec<Fact> {
    let mut facts = vec![
        Fact { name: BY_CPU, value: format!("{:.0} %", usage.cpu), is_chosen: Some(is_by_cpu) },
        Fact { name: BY_MEMORY, value: of(usage.used_memory, usage.total_memory), is_chosen: Some(!is_by_cpu) },
    ];
    let disk = usage.disks.first().map(|disk| of(disk.used, disk.total));
    facts.extend(disk.map(|value| Fact { name: "Disk", value, is_chosen: None }));
    let traffic = format!("\u{2193} {}/s", size(usage.received));
    facts.push(Fact { name: "Network", value: traffic, is_chosen: None });
    facts
}

fn of(used: u64, total: u64) -> String {
    let (used, total) = (size(used).replace(".0 ", " "), size(total).replace(".0 ", " "));
    match (used.split_once(' '), total.split_once(' ')) {
        (Some((number, unit)), Some((_, same))) if unit == same => format!("{number} of {total}"),
        _ => format!("{used} of {total}"),
    }
}

fn port_in(query: &str) -> &str {
    query.trim().trim_start_matches(':')
}

fn rows(snapshot: &Snapshot, query: &str, is_by_cpu: bool) -> Vec<Item> {
    let query = query.trim().to_lowercase();
    let port = Some(port_in(&query)).filter(|port| port.parse::<u16>().is_ok());
    let has_port = |group: &Group| group.ports.iter().any(|open| port.is_some_and(|port| starts(*open, port)));
    let mut groups: Vec<&Group> = snapshot.groups.iter().filter(|it| has_port(it) || fits(it, &query)).collect();
    groups.sort_by(|a, b| {
        let by_cpu = if is_by_cpu { b.cpu.total_cmp(&a.cpu) } else { Ordering::Equal };
        by_cpu.then_with(|| b.memory.cmp(&a.memory))
    });
    let is_exact = |group: &Group| group.ports.iter().any(|open| port == Some(open.to_string().as_str()));
    groups.sort_by_key(|group| !is_exact(group));
    let is_listed = |group: &Group| has_port(group) || (!group.ports.is_empty() && !group.is_system());
    let (with_ports, others): (Vec<&Group>, Vec<&Group>) = groups.into_iter().partition(|group| is_listed(group));
    let mut rows: Vec<Item> = with_ports.into_iter().map(|group| row(group, PORTS, port, is_by_cpu)).collect();
    if let Some(port) = port {
        let is_unknown = |open: u16, process: Option<u32>| {
            starts(open, port) && process.and_then(|process| snapshot.group_of(process)).is_none()
        };
        let mut unknown: Vec<u16> =
            snapshot.ports.iter().filter(|it| is_unknown(it.number, it.process)).map(|it| it.number).collect();
        unknown.dedup();
        rows.extend(unknown.into_iter().map(unknown_row));
    }
    rows.extend(others.into_iter().map(|group| row(group, PROGRAMS, port, is_by_cpu)));
    rows.truncate(MOST_ROWS);
    rows
}

fn starts(open: u16, port: &str) -> bool {
    open.to_string().starts_with(port)
}

fn fits(group: &Group, query: &str) -> bool {
    group.main.name.to_lowercase().contains(query)
        || group.about().to_lowercase().contains(query)
        || group.ids.iter().any(|id| id.number.to_string() == query)
}

fn row(group: &Group, section: &'static str, port: Option<&str>, is_by_cpu: bool) -> Item {
    let used = if is_by_cpu { format!("{:.1} %", group.cpu) } else { size(group.memory) };
    let is_found_by_id = section == PROGRAMS && port.is_some();
    let details = match section {
        PORTS => format!("{}  \u{b7}  {used}", ports(&group.ports, port)),
        _ if is_found_by_id => format!("Process ID {}", port.unwrap_or_default()),
        _ => used,
    };
    Item {
        subtitle: group.about(),
        description: details,
        section,
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::Process, group.main.name.clone(), format!("{PROCESS}{}", group.main.id.number))
    }
}

fn ports(open: &[u16], wanted: Option<&str>) -> String {
    let mut open = open.to_vec();
    open.sort_by_key(|open| wanted.is_some_and(|wanted| !starts(*open, wanted)));
    let mut names: Vec<String> = open.iter().take(MOST_PORTS).map(|open| format!(":{open}")).collect();
    if open.len() > MOST_PORTS {
        names.push(format!("+{}", open.len() - MOST_PORTS));
    }
    names.join("  ")
}

fn unknown_row(port: u16) -> Item {
    Item {
        description: format!(":{port}"),
        section: PORTS,
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::Process, UNKNOWN, format!("{PORT}{port}"))
    }
}

pub fn size(bytes: u64) -> String {
    let kilobytes = bytes as f64 / 1024.;
    let megabytes = kilobytes / 1024.;
    let gigabytes = megabytes / 1024.;
    if megabytes < 0.95 {
        format!("{kilobytes:.0} KB")
    } else if megabytes < 1000. {
        format!("{megabytes:.0} MB")
    } else if (100. ..1000.).contains(&gigabytes) {
        format!("{gigabytes:.0} GB")
    } else if gigabytes < 100. {
        format!("{gigabytes:.1} GB")
    } else {
        format!("{:.1} TB", gigabytes / 1024.)
    }
}

pub struct ProcessHandler(pub Watcher);

impl ProcessHandler {
    fn group(&self, item: &Item) -> Option<Group> {
        let number: u32 = item.id().strip_prefix(PROCESS)?.parse().ok()?;
        self.0.seen().as_ref()?.groups.iter().find(|group| group.main.id.number == number).cloned()
    }
}

impl ItemHandler for ProcessHandler {
    fn primary(&self) -> &'static str {
        "Kill"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        match self.group(item) {
            Some(group) => ask_to_end(&group, false, &self.0, launcher, item, cx),
            None if item.id().starts_with(PORT) => launcher.say(NOT_YOURS, cx),
            None => {}
        }
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let Some(group) = self.group(item) else { return Vec::new() };
        let mut all: Vec<Action> = group.ports.iter().take(MOST_PORTS).map(|port| open_in_browser(*port)).collect();
        all.extend(group.ports.first().map(|port| Action::copy("Copy Address", address(*port))));
        all.extend(actions(&group, &self.0, item));
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{Port, Process, ProcessId};

    fn program(number: u32, name: &str, ports: &[u16], memory: u64, cpu: f32) -> Group {
        let id = ProcessId { number, started: 1 };
        let main = Process {
            id,
            parent: None,
            name: name.to_string(),
            command: Vec::new(),
            path: None,
            folder: None,
            memory,
            cpu,
        };
        Group { main, ids: vec![id], memory, cpu, ports: ports.to_vec() }
    }

    fn found(query: &str, is_by_cpu: bool) -> Vec<(String, &'static str)> {
        let groups = vec![
            program(10, "node", &[3000, 5173], 300, 4.),
            program(11, "chrome", &[], 900, 1.),
            program(12, "code", &[], 500, 9.),
            program(13, "svchost", &[135], 100, 0.),
            program(14, "vite", &[300], 100, 0.),
        ];
        let stranger = Port { number: 5432, process: None, is_public: false };
        let snapshot = Snapshot { groups, ports: vec![stranger], usage: None };
        rows(&snapshot, query, is_by_cpu).into_iter().map(|row| (row.name, row.section)).collect()
    }

    #[test]
    fn shows_ports_above_programs() {
        let names = |by_cpu| found("", by_cpu).into_iter().map(|(name, _)| name).collect::<Vec<_>>();
        assert_eq!(names(false), ["node", "vite", "chrome", "code", "svchost"]);
        assert_eq!(names(true), ["node", "vite", "code", "chrome", "svchost"]);
        assert_eq!(found("", false)[1].1, PORTS);
        assert_eq!(found("", false)[4].1, PROGRAMS);
    }

    #[test]
    fn finds_ports_names_and_numbers() {
        assert_eq!(found("300", false)[0].0, "vite");
        assert_eq!(found(":3000", false), [("node".to_string(), PORTS)]);
        assert_eq!(found("135", false), [("svchost".to_string(), PORTS)]);
        assert_eq!(found("5432", false), [(UNKNOWN.to_string(), PORTS)]);
        assert_eq!(found("12", false), [("code".to_string(), PROGRAMS)]);
        assert!(found("8080", false).is_empty());
    }

    #[test]
    fn writes_ports() {
        assert_eq!(ports(&[1, 2, 3, 4, 5], None), ":1  :2  :3  +2");
        assert_eq!(ports(&[80, 443, 3000, 5173], Some("51")), ":5173  :80  :443  +1");
    }

    #[test]
    fn writes_sizes() {
        assert_eq!((size(0), size(300 * 1024)), ("0 KB".into(), "300 KB".into()));
        assert_eq!(size(2 * 1024 * 1024 * 1024 * 1024), "2.0 TB");
        assert_eq!(size(512 * 1024 * 1024), "512 MB");
        assert_eq!(size(3 * 1024 * 1024 * 1024 / 2), "1.5 GB");
        assert_eq!(of(98 << 27, 16 << 30), "12.2 of 16 GB");
        assert_eq!(of(512 << 20, 200 << 30), "512 MB of 200 GB");
    }
}
