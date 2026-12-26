use crate::core::{Services, Setting};
use crate::platform::{set_win_key, win_key_help};
use crate::ui::theme::BLUE;

pub fn add(services: &Services) {
    let name = if cfg!(windows) { "Open with the Windows key" } else { "Open with the Super key" };
    let setting = Setting::switch("General", name, ("grid-2x2", BLUE)).off().explain(win_key_help());
    services.setting_list.borrow_mut().add(setting.on_change(|new, _, _| set_win_key(new == "On")));
    if services.settings.borrow().get(name, "Off") == "On"
        && let Err(error) = set_win_key(true)
    {
        eprintln!("{error}");
    }
}
