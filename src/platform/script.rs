use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use async_channel::Sender;

const LAST_LINES: Duration = Duration::from_millis(500);

pub enum ScriptNews {
    Line(String),
    End(Option<i32>),
}

pub fn start_script(path: &Path, input: &str, folder: &Path, news: Sender<ScriptNews>) -> Result<u32, String> {
    let mut command = command_for(path, input)?;
    command.current_dir(folder).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    command.env("NO_COLOR", "1").env("PYTHONUNBUFFERED", "1").env("PYTHONIOENCODING", "utf-8");
    let mut child = in_own_group(&mut command).spawn().map_err(|error| format!("It could not start: {error}"))?;
    let number = child.id();
    let (done, finished) = mpsc::channel();
    let output = child.stdout.take().map(|output| Box::new(output) as Box<dyn Read + Send>);
    let errors = child.stderr.take().map(|errors| Box::new(errors) as Box<dyn Read + Send>);
    for source in [output, errors].into_iter().flatten() {
        let (news, done) = (news.clone(), done.clone());
        std::thread::spawn(move || {
            send_lines(source, &news);
            let _ = done.send(());
        });
    }
    std::thread::spawn(move || {
        let code = wait(&mut child);
        let _ = finished.recv_timeout(LAST_LINES).and_then(|()| finished.recv_timeout(LAST_LINES));
        let _ = news.send_blocking(ScriptNews::End(code));
    });
    Ok(number)
}

fn wait(child: &mut Child) -> Option<i32> {
    child.wait().ok()?.code()
}

fn send_lines(source: Box<dyn Read + Send>, news: &Sender<ScriptNews>) {
    let mut source = BufReader::new(source);
    let mut line = Vec::new();
    while source.read_until(b'\n', &mut line).is_ok_and(|length| length > 0) {
        if news.send_blocking(ScriptNews::Line(clean(&decode(&line)))).is_err() {
            return;
        }
        line.clear();
    }
}

fn clean(line: &str) -> String {
    let line = line.trim_end_matches(['\r', '\n']);
    let line = line.rsplit('\r').next().unwrap_or(line);
    let mut clean = String::new();
    let mut letters = line.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '\u{1b}' if letters.clone().next() == Some('[') => {
                letters.by_ref().skip(1).find(|letter| ('\u{40}'..='\u{7e}').contains(letter));
            }
            '\t' => clean.push_str("    "),
            letter if letter.is_control() => {}
            letter => clean.push(letter),
        }
    }
    clean
}

#[cfg(not(windows))]
pub use crate::platform::linux::script::{SCRIPT_ENDINGS, stop_script};
#[cfg(not(windows))]
use crate::platform::linux::script::{command_for, decode, in_own_group};
#[cfg(windows)]
pub use windows::{SCRIPT_ENDINGS, stop_script};
#[cfg(windows)]
use windows::{command_for, decode, in_own_group};

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::path::Path;
    use std::process::Command;

    use windows_sys::Win32::Globalization::{CP_OEMCP, MultiByteToWideChar};

    use crate::platform::command::output_of;
    use crate::platform::find_program;

    pub const SCRIPT_ENDINGS: [&str; 6] = ["ps1", "bat", "cmd", "py", "js", "mjs"];

    const NO_CONSOLE: u32 = 0x0800_0000;
    const QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];

    pub fn command_for(path: &Path, input: &str) -> Result<Command, String> {
        let ending = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
        let mut command = match ending.as_str() {
            "ps1" => return Ok(powershell(path, input)),
            "bat" | "cmd" => Command::new(path),
            "py" => with(&["py", "python"], path)?,
            _ => with(&["node"], path)?,
        };
        if !input.is_empty() {
            command.arg(input);
        }
        Ok(command)
    }

    fn with(programs: &[&str], path: &Path) -> Result<Command, String> {
        let program = programs.iter().find_map(|program| find_program(program));
        let mut command = Command::new(program.ok_or_else(|| format!("{} is not installed", programs[0]))?);
        command.arg(path);
        Ok(command)
    }

    fn powershell(path: &Path, input: &str) -> Command {
        let input = if input.is_empty() { String::new() } else { quoted(input) };
        let text = format!(
            "[Console]::OutputEncoding = [Text.Encoding]::UTF8; & {} {input}; exit $LASTEXITCODE",
            quoted(&path.to_string_lossy())
        );
        let mut command = Command::new(find_program("pwsh").unwrap_or_else(|| "powershell".into()));
        command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &text]);
        command
    }

    fn quoted(text: &str) -> String {
        let text: String = text.chars().flat_map(|c| [Some(c), QUOTES.contains(&c).then_some(c)]).flatten().collect();
        format!("'{text}'")
    }

    pub fn in_own_group(command: &mut Command) -> &mut Command {
        command.creation_flags(NO_CONSOLE)
    }

    pub fn decode(line: &[u8]) -> String {
        if let Ok(text) = std::str::from_utf8(line) {
            return text.to_string();
        }
        let mut wide = vec![0u16; line.len()];
        let (length, space) = (line.len() as i32, wide.len() as i32);
        let count = unsafe { MultiByteToWideChar(CP_OEMCP, 0, line.as_ptr(), length, wide.as_mut_ptr(), space) };
        String::from_utf16_lossy(&wide[..count.max(0) as usize])
    }

    pub fn stop_script(number: u32) {
        let _ = output_of("taskkill", &["/PID", &number.to_string(), "/T", "/F"]);
    }
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn cleans_the_output_of_terminal_programs() {
        assert_eq!(clean("\u{1b}[32mok\u{1b}[0m done\r\n"), "ok done");
        assert_eq!(clean("10 %\r50 %\r100 %\n"), "100 %");
        assert_eq!(clean("a\tb\u{7}"), "a    b");
    }

    #[test]
    #[cfg(unix)]
    fn runs_and_stops_scripts() {
        use super::*;

        let folder = std::env::temp_dir().join(format!("wincast-script-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let run = |text: &str, stop: bool| {
            let path = folder.join("test.sh");
            std::fs::write(&path, text).unwrap();
            let (sender, news) = async_channel::bounded(100);
            let number = start_script(&path, "it's me", &folder, sender).unwrap();
            let (mut lines, mut code) = (Vec::new(), None);
            while let Ok(ScriptNews::Line(line)) = news.recv_blocking().inspect(|news| {
                if let ScriptNews::End(end) = news {
                    code = Some(*end);
                }
            }) {
                lines.push(line);
                if stop {
                    stop_script(number);
                }
            }
            (lines, code)
        };
        assert_eq!(run("echo \"hello $1\"; exit 3", false), (vec!["hello it's me".to_string()], Some(Some(3))));
        assert_eq!(run("echo wait; sleep 60 & sleep 60", true), (vec!["wait".to_string()], Some(None)));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
