#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod features;
mod platform;
mod storage;
mod ui;

fn main() {
    let is_hidden = std::env::args().any(|argument| argument == "--hidden");
    let (sender, signals) = async_channel::unbounded();
    if !platform::claim_instance(sender.clone(), is_hidden) {
        println!("WinCast is already running");
        return;
    }
    if is_hidden {
        platform::wait_for_desktop(&signals);
    }
    platform::send_hotkeys(sender);
    app::run(is_hidden, signals);
}
