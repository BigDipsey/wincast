use crate::core::{Services, Setting};
use crate::platform::set_autostart;
use crate::ui::theme::GREEN;

pub fn add(services: &Services) {
    let setting = Setting::switch("General", "Open at login", ("power", GREEN)).off();
    services.setting_list.borrow_mut().add(setting.on_change(|new, _, _| set_autostart(new == "On")));
}
