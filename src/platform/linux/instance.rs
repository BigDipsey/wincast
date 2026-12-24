use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;

use async_channel::Sender;

use crate::platform::Signal;

const TOGGLE: u8 = b't';

pub fn claim_instance(signals: Sender<Signal>, is_hidden: bool) -> bool {
    let address = address();
    if let Ok(mut running) = UnixStream::connect(&address) {
        if !is_hidden {
            let _ = running.write_all(&[TOGGLE]);
        }
        return false;
    }
    let _ = std::fs::remove_file(&address);
    match UnixListener::bind(&address) {
        Ok(listener) => drop(std::thread::spawn(move || listen(listener, signals))),
        Err(error) => eprintln!("could not listen for other starts: {error}"),
    }
    true
}

fn listen(listener: UnixListener, signals: Sender<Signal>) {
    for mut other in listener.incoming().flatten() {
        let mut message = [0];
        if other.read_exact(&mut message).is_ok() && message[0] == TOGGLE {
            let _ = signals.send_blocking(Signal::Toggle);
        }
    }
}

fn address() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(folder) => PathBuf::from(folder).join("wincast.sock"),
        None => std::env::temp_dir().join(format!("wincast-{}.sock", std::env::var("USER").unwrap_or_default())),
    }
}
