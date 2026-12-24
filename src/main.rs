#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod features;
mod platform;
mod storage;
mod ui;

fn main() {
    if !platform::is_only_instance() {
        println!("WinCast is already running");
        return;
    }
    let is_hidden = std::env::args().any(|argument| argument == "--hidden");
    app::run(is_hidden);
}
