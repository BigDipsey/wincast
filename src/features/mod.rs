mod commands;
mod home;
mod quit;

use crate::core::{Features, Services};

pub fn all(services: &Services) -> Features {
    let mut features = Features::default();
    home::add(&mut features, services);
    commands::add(&mut features, services);
    quit::add(&mut features, services);
    features
}
