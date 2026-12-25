use crate::core::{Services, Setting};
use crate::platform::set_win_key;
use crate::ui::theme::BLUE;

const NAME: &str = "Open with the Windows key";

pub fn add(services: &Services) {
    let setting = Setting::switch("General", NAME, ("grid-2x2", BLUE)).off();
    services.setting_list.borrow_mut().add(setting.on_change(|new, _, _| set_win_key(new == "On")));
    if services.settings.borrow().get(NAME, "Off") == "On"
        && let Err(error) = set_win_key(true)
    {
        eprintln!("{error}");
    }
}
