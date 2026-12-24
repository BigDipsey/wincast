use std::rc::Rc;

pub trait SystemSettings {
    fn has(&self, page: &str) -> bool;

    fn open(&self, page: &str) -> Result<(), String>;
}

pub fn system_settings() -> Rc<dyn SystemSettings> {
    #[cfg(windows)]
    return Rc::new(WindowsSettings);
    #[cfg(not(windows))]
    return Rc::new(crate::platform::linux::settings::LinuxSettings::detect());
}

#[cfg(windows)]
struct WindowsSettings;

#[cfg(windows)]
impl SystemSettings for WindowsSettings {
    fn has(&self, _: &str) -> bool {
        true
    }

    fn open(&self, page: &str) -> Result<(), String> {
        open::that_detached(format!("ms-settings:{page}")).map_err(|error| format!("Could not open it: {error}"))
    }
}
