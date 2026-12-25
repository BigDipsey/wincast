use std::os::windows::process::CommandExt;
use std::process::Command;

const NO_CONSOLE: u32 = 0x0800_0000;

pub fn output_of(program: &str, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new(program).args(arguments).creation_flags(NO_CONSOLE).output();
    let output = output.map_err(|error| error.to_string())?;
    match output.status.success() {
        true => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        false => Err(format!("{program} did not work")),
    }
}
