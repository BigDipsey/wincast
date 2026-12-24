#[cfg(windows)]
pub fn set_autostart(on: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const NO_CONSOLE: u32 = 0x0800_0000;

    let mut command = std::process::Command::new("reg");
    if on {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let quoted = format!("\"{}\" --hidden", exe.display());
        command.args(["add", KEY, "/v", "WinCast", "/t", "REG_SZ", "/d", quoted.as_str(), "/f"]);
    } else {
        command.args(["delete", KEY, "/v", "WinCast", "/f"]);
    }
    match command.creation_flags(NO_CONSOLE).output() {
        Ok(output) if output.status.success() => Ok(()),
        _ => Err("Windows did not accept the change".to_string()),
    }
}

#[cfg(not(windows))]
pub fn set_autostart(on: bool) -> Result<(), String> {
    let folder = crate::platform::config_folder().ok_or("No settings folder found")?.join("autostart");
    let file = folder.join("wincast.desktop");
    if !on {
        return std::fs::remove_file(file).map_err(|error| error.to_string());
    }
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let entry = format!("[Desktop Entry]\nType=Application\nName=WinCast\nExec=\"{}\" --hidden\n", exe.display());
    std::fs::create_dir_all(&folder).and_then(|()| std::fs::write(file, entry)).map_err(|error| error.to_string())
}
