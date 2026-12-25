use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use async_channel::Sender;

use crate::platform::Signal;

const TOGGLE: u8 = b't';
const RESPONDS: u8 = b'y';
const HANGS: u8 = b'n';
const PATIENCE: Duration = Duration::from_secs(5);
const LONGEST_ANSWER: Duration = Duration::from_secs(8);

pub fn claim_instance(signals: Sender<Signal>, is_hidden: bool) -> bool {
    let address = address();
    if let Ok(running) = UnixStream::connect(&address) {
        if is_hidden || !hangs(running) {
            println!("WinCast is already running");
            return false;
        }
        println!("The running WinCast did not respond and is replaced");
    }
    let _ = std::fs::remove_file(&address);
    match UnixListener::bind(&address) {
        Ok(listener) => drop(std::thread::spawn(move || listen(listener, signals))),
        Err(error) => eprintln!("could not listen for other starts: {error}"),
    }
    true
}

fn hangs(mut running: UnixStream) -> bool {
    let mut answer = [RESPONDS];
    let _ = running.set_read_timeout(Some(LONGEST_ANSWER));
    let _ = running.write_all(&[TOGGLE]).and_then(|()| running.read_exact(&mut answer));
    answer == [HANGS]
}

fn listen(listener: UnixListener, signals: Sender<Signal>) {
    for mut other in listener.incoming().flatten() {
        let mut message = [0];
        if other.read_exact(&mut message).is_err() || message != [TOGGLE] {
            continue;
        }
        let (answer, answered) = mpsc::channel();
        let _ = signals.send_blocking(Signal::Toggle(answer));
        if answered.recv_timeout(PATIENCE) == Err(mpsc::RecvTimeoutError::Timeout) {
            let _ = other.write_all(&[HANGS]);
            quit_at_once();
        }
        let _ = other.write_all(&[RESPONDS]);
    }
}

fn quit_at_once() -> ! {
    unsafe { libc::_exit(1) }
}

fn address() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(folder) => PathBuf::from(folder).join("wincast.sock"),
        None => std::env::temp_dir().join(format!("wincast-{}.sock", std::env::var("USER").unwrap_or_default())),
    }
}
