use std::path::Path;

#[derive(Clone, Copy)]
pub struct Installer {
    pub file: &'static str,
    pub needs_password: bool,
    pub install: fn(&Path) -> Result<(), String>,
}

#[cfg(windows)]
mod windows {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use super::Installer;

    const SETUP: Installer = Installer { file: "wincast-windows-setup.exe", needs_password: false, install: run };

    pub fn installer() -> Option<Installer> {
        let program = std::env::current_exe().ok()?;
        program.with_file_name("uninstall.exe").is_file().then_some(SETUP)
    }

    pub fn update_folder() -> PathBuf {
        std::env::temp_dir().join("wincast-update")
    }

    fn run(setup: &Path) -> Result<(), String> {
        let started = Command::new(setup).args(["/S", "/UPDATE"]).spawn();
        started.map(|_| ()).map_err(|error| format!("Could not start the installer: {error}"))
    }
}

#[cfg(not(windows))]
pub use crate::platform::linux::update::{installer, update_folder};
#[cfg(windows)]
pub use windows::{installer, update_folder};
