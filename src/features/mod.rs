mod home;

use crate::core::{Features, Services};

pub fn all(services: &Services) -> Features {
    let mut features = Features::default();
    home::add(&mut features, services);
    features
}
