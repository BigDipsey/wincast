use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(10);
const CHECK: Duration = Duration::from_millis(50);

static SOUND: AtomicU32 = AtomicU32::new(0);

pub fn play_sound(path: &Path) {
    let (path, sound) = (path.to_path_buf(), SOUND.fetch_add(1, Ordering::Relaxed) + 1);
    std::thread::spawn(move || {
        let end = Instant::now() + LONGEST;
        let is_wanted = || SOUND.load(Ordering::Relaxed) == sound && Instant::now() < end;
        if let Err(error) = play(&path, &is_wanted) {
            eprintln!("Could not play {}: {error}", path.display());
        }
    });
}

pub fn stop_sound() {
    SOUND.fetch_add(1, Ordering::Relaxed);
}

#[cfg(windows)]
pub const SOUND_ENDINGS: [&str; 4] = ["mp3", "wav", "wma", "m4a"];
#[cfg(not(windows))]
pub const SOUND_ENDINGS: [&str; 5] = ["mp3", "wav", "ogg", "flac", "m4a"];

#[cfg(windows)]
fn play(path: &Path, is_wanted: &dyn Fn() -> bool) -> Result<(), String> {
    use windows_sys::Win32::Media::Multimedia::mciSendStringW;

    const NAME: &str = "wincast_sound";

    let send = |command: &str| {
        let command: Vec<u16> = command.encode_utf16().chain([0]).collect();
        let mut answer = [0u16; 64];
        let size = answer.len() as u32;
        let error = unsafe { mciSendStringW(command.as_ptr(), answer.as_mut_ptr(), size, std::ptr::null_mut()) };
        let end = answer.iter().position(|letter| *letter == 0).unwrap_or(0);
        if error == 0 { Ok(String::from_utf16_lossy(&answer[..end])) } else { Err(format!("error {error}")) }
    };
    let path = path.to_string_lossy();
    send(&format!("open \"{path}\" type mpegvideo alias {NAME}"))
        .or_else(|_| send(&format!("open \"{path}\" alias {NAME}")))?;
    let result = send(&format!("play {NAME}"));
    while result.is_ok() && is_wanted() && send(&format!("status {NAME} mode")).is_ok_and(|mode| mode == "playing") {
        std::thread::sleep(CHECK);
    }
    let _ = send(&format!("close {NAME}"));
    result.map(|_| ())
}

#[cfg(not(windows))]
fn play(path: &Path, is_wanted: &dyn Fn() -> bool) -> Result<(), String> {
    use std::process::{Command, Stdio};

    const PLAYERS: [(&str, &[&str]); 6] = [
        ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet"]),
        ("mpv", &["--no-video", "--no-terminal"]),
        ("gst-play-1.0", &["--quiet", "--no-interactive"]),
        ("pw-play", &[]),
        ("paplay", &[]),
        ("aplay", &["--quiet"]),
    ];

    for (player, options) in PLAYERS {
        let mut command = Command::new(player);
        command.args(options).arg(path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        let Ok(mut child) = command.spawn() else { continue };
        let ending = loop {
            match child.try_wait() {
                Ok(None) if is_wanted() => std::thread::sleep(CHECK),
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Ok(());
                }
                ending => break ending,
            }
        };
        if ending.is_ok_and(|ending| ending.is_some_and(|ending| ending.success())) {
            return Ok(());
        }
    }
    Err("install ffplay, mpv or PipeWire to hear it".to_string())
}
