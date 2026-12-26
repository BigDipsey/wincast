use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use super::apps::is_installed;

pub const SCRIPT_ENDINGS: [&str; 6] = ["sh", "bash", "py", "js", "mjs", "rb"];

const EXECUTABLE: u32 = 0o111;
const PATIENCE: Duration = Duration::from_secs(2);

pub fn command_for(path: &Path, input: &str) -> Result<Command, String> {
    let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let is_program = std::fs::metadata(path).is_ok_and(|data| data.permissions().mode() & EXECUTABLE != 0);
    let has_start = std::fs::read(path).is_ok_and(|text| text.starts_with(b"#!"));
    let mut command = if is_program && has_start {
        Command::new(path)
    } else {
        let program = match ending.as_str() {
            "py" => "python3",
            "js" | "mjs" => "node",
            "rb" => "ruby",
            "bash" => "bash",
            _ => "sh",
        };
        if !is_installed(program) {
            return Err(format!("{program} is not installed"));
        }
        let mut command = Command::new(program);
        command.arg(path);
        command
    };
    if !input.is_empty() {
        command.arg(input);
    }
    Ok(command)
}

pub fn in_own_group(command: &mut Command) -> &mut Command {
    command.process_group(0)
}

pub fn decode(line: &[u8]) -> String {
    String::from_utf8_lossy(line).into_owned()
}

pub fn stop_script(number: u32) {
    let send = move |signal| unsafe { libc::kill(-(number as i32), signal) };
    if send(libc::SIGTERM) == 0 {
        std::thread::spawn(move || {
            std::thread::sleep(PATIENCE);
            send(libc::SIGKILL);
        });
    }
}
