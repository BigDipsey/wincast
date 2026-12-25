mod admin;
mod ai;
mod apps;
mod autostart;
mod calculator;
mod clipboard;
mod commands;
mod emoji;
mod favorites;
mod files;
mod home;
mod hotkeys;
mod library;
mod look;
mod quicklinks;
mod quit;
mod settings;
mod snippets;
mod system;
mod system_settings;
mod units;
mod web;
#[cfg(windows)]
mod win_key;
mod window_management;

use crate::core::{Features, Services};

pub fn all(services: &Services) -> Features {
    let mut features = Features::default();
    home::add(&mut features, services);
    ai::add(&mut features, services);
    apps::add(&mut features, services);
    commands::add(&mut features, services);
    files::add(&mut features, services);
    admin::add(&mut features, services);
    web::add(&mut features, services);
    calculator::add(&mut features, services);
    units::add(services);
    clipboard::add(&mut features, services);
    emoji::add(&mut features, services);
    system::add(&mut features, services);
    system_settings::add(&mut features, services);
    window_management::add(&mut features, services);
    quicklinks::add(&mut features, services);
    snippets::add(&mut features, services);
    favorites::add(&mut features, services);
    autostart::add(services);
    #[cfg(windows)]
    win_key::add(services);
    look::add(&mut features, services);
    settings::add(&mut features, services);
    hotkeys::add(&mut features, services);
    settings::add_actions(&mut features);
    quit::add(&mut features, services);
    features
}
