use std::time::{Duration, Instant};

use async_channel::Receiver;

use super::x11::Desktop;
use crate::platform::Signal;

const PAUSE: Duration = Duration::from_millis(100);
const SETTLING: Duration = Duration::from_secs(10);
const LONGEST_WAIT: Duration = Duration::from_secs(60);

pub fn wait_for_desktop(signals: &Receiver<Signal>) {
    let start = Instant::now();
    let mut ready: Option<Instant> = None;
    while signals.is_empty() && start.elapsed() < LONGEST_WAIT {
        if ready.is_none() && has_window_manager() {
            ready = Some(Instant::now());
        }
        if ready.is_some_and(|ready| ready.elapsed() >= SETTLING) {
            return;
        }
        std::thread::sleep(PAUSE);
    }
}

fn has_window_manager() -> bool {
    if std::env::var_os("DISPLAY").is_none_or(|display| display.is_empty()) {
        return true;
    }
    Desktop::connect().is_some_and(|desktop| desktop.has_window_manager())
}
