use std::process::Command;

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

pub fn set_autostart(on: bool) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("Open at login only works on Windows".to_string());
    }
    let mut command = Command::new("reg");
    if on {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let quoted = format!("\"{}\" --hidden", exe.display());
        command.args(["add", KEY, "/v", "WinCast", "/t", "REG_SZ", "/d", quoted.as_str(), "/f"]);
    } else {
        command.args(["delete", KEY, "/v", "WinCast", "/f"]);
    }
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    match command.output() {
        Ok(output) if output.status.success() => Ok(()),
        _ => Err("Windows did not accept the change".to_string()),
    }
}
