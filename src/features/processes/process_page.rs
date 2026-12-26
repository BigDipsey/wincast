use std::cmp::Ordering;

use gpui_kit::{Context, Window};

use super::ending::{actions, ask_to_end, open_in_browser};
use super::group::Group;
use super::watcher::Watcher;
use super::{ORDER, SETTING};
use crate::core::{Action, Item, ItemHandler, Kind, Launcher, Page, Shared, Trailing};
use crate::storage::Settings;

pub const NAME: &str = "Processes";
pub const BY_MEMORY: &str = "Memory";
pub const BY_CPU: &str = "CPU";

const ID: &str = "process:";
const MOST_ROWS: usize = 100;

pub struct ProcessPage {
    pub watcher: Watcher,
    pub settings: Shared<Settings>,
}

impl Page for ProcessPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefix(&self) -> Option<&'static str> {
        Some("kill ")
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn placeholder(&self) -> &'static str {
        "Search by name, port or process ID..."
    }

    fn empty_text(&self, _: &str) -> &'static str {
        if self.watcher.seen().is_none() { "Reading processes..." } else { "No results" }
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        self.watcher.start(cx);
        let seen = self.watcher.seen();
        let Some(snapshot) = seen.as_ref() else { return Vec::new() };
        let query = query.trim().to_lowercase();
        let mut found: Vec<&Group> = snapshot.groups.iter().filter(|group| fits(group, &query)).collect();
        let is_by_cpu = self.settings.borrow().get(ORDER, BY_MEMORY) == BY_CPU;
        found.sort_by(|a, b| {
            let by_cpu = if is_by_cpu { b.cpu.total_cmp(&a.cpu) } else { Ordering::Equal };
            by_cpu.then_with(|| b.memory.cmp(&a.memory))
        });
        found.into_iter().take(MOST_ROWS).map(row).collect()
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        self.watcher.stop();
    }
}

fn fits(group: &Group, query: &str) -> bool {
    let port = query.trim_start_matches(':');
    group.main.name.to_lowercase().contains(query)
        || group.details().to_lowercase().contains(query)
        || group.ids.iter().any(|id| id.number.to_string() == query)
        || group.ports.iter().any(|open| open.to_string() == port)
}

fn row(group: &Group) -> Item {
    Item {
        subtitle: group.details(),
        description: format!("{:.1} %  \u{b7}  {}", group.cpu, size(group.memory)),
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::Process, group.main.name.clone(), format!("{ID}{}", group.main.id.number))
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
    } else if gigabytes < 1000. {
        format!("{gigabytes:.1} GB")
    } else {
        format!("{:.1} TB", gigabytes / 1024.)
    }
}

pub struct ProcessHandler(pub Watcher);

impl ProcessHandler {
    fn group(&self, item: &Item) -> Option<Group> {
        let number: u32 = item.id().strip_prefix(ID)?.parse().ok()?;
        self.0.seen().as_ref()?.groups.iter().find(|group| group.main.id.number == number).cloned()
    }
}

impl ItemHandler for ProcessHandler {
    fn primary(&self) -> &'static str {
        "Kill Process"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        if let Some(group) = self.group(item) {
            ask_to_end(&group, false, &self.0, launcher, item, cx);
        }
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let Some(group) = self.group(item) else { return Vec::new() };
        let mut actions = actions(&group, &self.0, item);
        actions.extend(group.ports.first().map(|port| open_in_browser(*port)));
        actions.push(sort_by(BY_CPU, "Sort by CPU"));
        actions.push(sort_by(BY_MEMORY, "Sort by Memory"));
        actions
    }
}

fn sort_by(order: &'static str, name: &'static str) -> Action {
    Action::new(name, "arrow-down-up", move |launcher, _, cx| {
        launcher.services.settings.borrow_mut().set(ORDER, order);
        launcher.refresh(cx);
    })
}

#[cfg(test)]
mod tests {
    use super::size;

    #[test]
    fn writes_sizes() {
        assert_eq!((size(0), size(300 * 1024)), ("0 KB".into(), "300 KB".into()));
        assert_eq!(size(2 * 1024 * 1024 * 1024 * 1024), "2.0 TB");
        assert_eq!(size(512 * 1024 * 1024), "512 MB");
        assert_eq!(size(3 * 1024 * 1024 * 1024 / 2), "1.5 GB");
    }
}
