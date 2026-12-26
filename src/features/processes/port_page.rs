use gpui_kit::{Context, Window};

use super::SETTING;
use super::ending::{actions, address, ask_to_end, open_in_browser};
use super::group::{Group, join};
use super::watcher::{Snapshot, Watcher};
use crate::core::{Action, Item, ItemHandler, Kind, Launcher, Page, Trailing};
use crate::platform::Port;

pub const NAME: &str = "Ports";

const ID: &str = "port:";
const UNKNOWN: &str = "Another user's program";
const NOT_YOURS: &str = "This program belongs to another user";

pub struct PortPage(pub Watcher);

impl Page for PortPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefix(&self) -> Option<&'static str> {
        Some("port ")
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn placeholder(&self) -> &'static str {
        "Search by port or program..."
    }

    fn empty_text(&self, query: &str) -> &'static str {
        match query.trim_start_matches(':').parse::<u16>() {
            _ if self.0.seen().is_none() => "Looking for open ports...",
            Ok(_) => "This port is free",
            Err(_) => "No results",
        }
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        self.0.start(cx);
        let seen = self.0.seen();
        seen.as_ref().map(|snapshot| rows(snapshot, query)).unwrap_or_default()
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        self.0.stop();
    }
}

fn rows(snapshot: &Snapshot, query: &str) -> Vec<Item> {
    let query = query.trim().trim_start_matches(':').to_lowercase();
    let mut rows: Vec<Item> = Vec::new();
    for port in &snapshot.ports {
        let group = port.process.and_then(|process| snapshot.group_of(process));
        let new = row(port, group);
        let fits = port.number.to_string().starts_with(&query) || new.subtitle.to_lowercase().contains(&query);
        if fits && rows.iter().all(|row| row.path != new.path) {
            rows.push(new);
        }
    }
    rows.sort_by_key(|row| row.name != query);
    rows
}

fn row(port: &Port, group: Option<&Group>) -> Item {
    let process = group.map(|group| group.main.id.number);
    let program = match group {
        Some(group) => join([group.main.name.clone(), group.about()]),
        None => UNKNOWN.to_string(),
    };
    let reach = if port.is_public { "Open to your network" } else { "Only this PC" };
    Item {
        subtitle: program,
        description: reach.to_string(),
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::Port, port.number.to_string(), format!("{ID}{}/{}", port.number, process.unwrap_or(0)))
    }
}

pub struct PortHandler(pub Watcher);

impl PortHandler {
    fn group(&self, item: &Item) -> Option<Group> {
        let id = item.id();
        let process = id.strip_prefix(ID)?.split_once('/')?.1.parse().ok()?;
        self.0.seen().as_ref()?.group_of(process).cloned()
    }
}

impl ItemHandler for PortHandler {
    fn primary(&self) -> &'static str {
        "Kill Process"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        match self.group(item) {
            Some(group) => ask_to_end(&group, false, &self.0, launcher, item, cx),
            None => launcher.say(NOT_YOURS, cx),
        }
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let port = item.name.parse().unwrap_or_default();
        let mut all = vec![open_in_browser(port), Action::copy("Copy Address", address(port))];
        all.extend(self.group(item).map(|group| actions(&group, &self.0, item)).unwrap_or_default());
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_exact_port_first() {
        let port = |number| Port { number, process: None, is_public: number == 3000 };
        let snapshot = Snapshot { groups: Vec::new(), ports: vec![port(300), port(3000), port(8080)] };
        let names = |query| rows(&snapshot, query).into_iter().map(|row| row.name).collect::<Vec<_>>();
        assert_eq!(names("3000"), ["3000"]);
        assert_eq!(names(":300"), ["300", "3000"]);
        assert_eq!(names("").len(), 3);
        assert_eq!(rows(&snapshot, "3000")[0].description, "Open to your network");
    }
}
