#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod core;
mod features;
mod platform;
mod storage;
mod ui;

fn main() {
    app::run();
}
