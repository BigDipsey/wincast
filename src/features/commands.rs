use crate::core::{CommandHandler, CommandSource, Features, Kind, Services};

pub fn add(features: &mut Features, services: &Services) {
    services.catalog.borrow_mut().add(CommandSource(services.commands.clone()));
    features.handler(Kind::Command, CommandHandler(services.commands.clone()));
}
