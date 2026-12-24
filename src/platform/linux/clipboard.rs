use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering};

use x11rb::connection::Connection;
use x11rb::protocol::xfixes::{ConnectionExt as _, SelectionEventMask};

use super::x11::Desktop;

pub fn clipboard_version() -> u32 {
    static WATCHER: OnceLock<Option<Desktop>> = OnceLock::new();
    static VERSION: AtomicU32 = AtomicU32::new(1);

    let has_news = match WATCHER.get_or_init(watch) {
        Some(desktop) => std::iter::from_fn(|| desktop.server.poll_for_event().ok().flatten()).count() > 0,
        None => true,
    };
    VERSION.fetch_add(has_news.into(), Ordering::Relaxed) + u32::from(has_news)
}

fn watch() -> Option<Desktop> {
    let desktop = Desktop::connect()?;
    desktop.server.xfixes_query_version(5, 0).ok()?.reply().ok()?;
    let clipboard = desktop.atom("CLIPBOARD").ok()?;
    let events = SelectionEventMask::SET_SELECTION_OWNER;
    desktop.server.xfixes_select_selection_input(desktop.root, clipboard, events).ok()?.check().ok()?;
    Some(desktop)
}
