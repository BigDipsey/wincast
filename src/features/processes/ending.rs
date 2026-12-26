use std::rc::Rc;

use gpui_kit::{Context, Window};

use super::group::Group;
use super::watcher::Watcher;
use crate::core::{Action, Item, Launcher, Question};
use crate::platform::end_processes;

const UNSAVED: &str = "Unsaved work in it can be lost.";

pub fn ask_to_end(
    group: &Group,
    is_forced: bool,
    watcher: &Watcher,
    launcher: &mut Launcher,
    item: &Item,
    cx: &mut Context<Launcher>,
) {
    let watcher = watcher.clone();
    let (name, ids) = (group.main.name.clone(), group.ids.clone());
    let message = match ids.len() {
        1 => UNSAVED.to_string(),
        count => format!("All {count} processes of it end. {UNSAVED}"),
    };
    let title = format!("Kill {name}?");
    let confirm = Rc::new(move |launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>| {
        let (name, ids, watcher) = (name.clone(), ids.clone(), watcher.clone());
        launcher.say(format!("Ending {name}..."), cx);
        let ending = cx.background_executor().spawn(async move { end_processes(&ids, is_forced) });
        cx.spawn(async move |launcher, cx| {
            let notice = match ending.await {
                Ok(()) => format!("{name} has ended"),
                Err(error) => format!("{name}: {error}"),
            };
            let _ = launcher.update(cx, |launcher, cx| {
                launcher.say(notice, cx);
                watcher.look_again(cx);
            });
        })
        .detach();
    });
    launcher.ask(Question { item: item.clone(), title, message, button: "Kill", confirm }, cx);
}

pub fn actions(group: &Group, watcher: &Watcher, item: &Item) -> Vec<Action> {
    let mut actions = Vec::new();
    if !cfg!(windows) {
        let (group, watcher, item) = (group.clone(), watcher.clone(), item.clone());
        let force = Action::new("Force Kill", "skull", move |launcher, _, cx| {
            ask_to_end(&group, true, &watcher, launcher, &item, cx);
        });
        actions.push(force.destructive());
    }
    actions.push(Action::copy("Copy Process ID", group.main.id.number.to_string()));
    if !group.main.command.is_empty() {
        actions.push(Action::copy("Copy Command", group.main.command.join(" ")));
    }
    actions.extend(group.main.path.as_deref().map(Action::show_in_explorer));
    actions
}

pub fn open_in_browser(port: u16) -> Action {
    Action::new("Open in Browser", "globe", move |launcher, window, cx| {
        launcher.open_target(address(port).as_ref(), window, cx);
    })
}

pub fn address(port: u16) -> String {
    format!("http://localhost:{port}")
}
