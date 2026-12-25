#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod features;
mod platform;
mod storage;
mod ui;

use storage::Settings;

fn main() {
    let has = |option: &str| std::env::args().any(|argument| argument == option);
    let is_hidden = has("--hidden");
    let (sender, signals) = async_channel::unbounded();
    if !platform::claim_instance(sender.clone(), is_hidden) {
        return;
    }
    if is_hidden {
        platform::wait_for_desktop(&signals);
    }
    let wants_setup = has("--setup") || (!is_hidden && Settings::is_first_start());
    platform::send_hotkeys(sender);
    app::run(is_hidden, wants_setup, signals);
}
