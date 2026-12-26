mod admin;
mod apps;
mod autostart;
mod calculator;
mod clipboard;
mod commands;
mod developer;
mod emoji;
mod favorites;
mod files;
mod hidden;
mod home;
mod hotkeys;
mod library;
mod look;
mod processes;
mod quicklinks;
mod quit;
mod scripts;
mod settings;
mod setup;
mod snippets;
mod system;
mod system_settings;
mod timer;
mod units;
mod usage;
mod web;
mod win_key;
mod window_management;

use crate::core::{Features, Services};

pub use settings::SHORTCUT as SETTINGS_SHORTCUT;
pub use setup::NAME as SETUP;

pub fn all(services: &Services) -> Features {
    let mut features = Features::default();
    home::add(&mut features, services);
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
    usage::add(services);
    processes::add(&mut features, services);
    developer::add(&mut features, services);
    timer::add(&mut features, services);
    quicklinks::add(&mut features, services);
    scripts::add(&mut features, services);
    snippets::add(&mut features, services);
    favorites::add(&mut features, services);
    hidden::add(&mut features, services);
    autostart::add(services);
    win_key::add(services);
    settings::add(&mut features, services);
    look::add(&mut features, services);
    hotkeys::add(&mut features, services);
    setup::add(services);
    quit::add(&mut features, services);
    features
}
