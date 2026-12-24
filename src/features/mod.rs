mod apps;
mod calculator;
mod commands;
mod files;
mod home;
mod hotkeys;
mod quit;
mod settings;
mod units;
mod walk;
mod web;

use crate::core::{Features, Services};

pub fn all(services: &Services) -> Features {
    let mut features = Features::default();
    home::add(&mut features, services);
    apps::add(&mut features, services);
    commands::add(&mut features, services);
    files::add(&mut features, services);
    web::add(&mut features, services);
    calculator::add(&mut features, services);
    units::add(services);
    settings::add(&mut features, services);
    hotkeys::add(&mut features, services);
    settings::add_actions(&mut features);
    quit::add(&mut features, services);
    features
}
