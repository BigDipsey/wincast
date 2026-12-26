use std::collections::HashMap;
use std::path::Path;

use crate::platform::Port;

const LISTENING: &str = "0A";
const LOOPBACK: [&str; 3] = ["7F", "00000000000000000000000001000000", "0000000000000000FFFF00000100007F"];

pub fn listening() -> Vec<Port> {
    let tables = ["/proc/net/tcp", "/proc/net/tcp6"].map(|file| std::fs::read_to_string(file).unwrap_or_default());
    let sockets: Vec<Socket> = tables.iter().flat_map(|table| table.lines().filter_map(Socket::read)).collect();
    let owners = owners();
    let port = |socket: Socket| {
        let owners = owners.get(&socket.id).cloned().unwrap_or_default();
        let processes = if owners.is_empty() { vec![None] } else { owners.into_iter().map(Some).collect() };
        processes.into_iter().map(move |process| Port { number: socket.port, process, is_public: socket.is_public })
    };
    sockets.into_iter().flat_map(port).collect()
}

#[derive(PartialEq, Debug)]
struct Socket {
    port: u16,
    id: u64,
    is_public: bool,
}

impl Socket {
    fn read(line: &str) -> Option<Self> {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (address, port) = words.get(1)?.split_once(':')?;
        if *words.get(3)? != LISTENING {
            return None;
        }
        let is_local = if address.len() == 8 { address.ends_with(LOOPBACK[0]) } else { LOOPBACK.contains(&address) };
        Some(Socket {
            port: u16::from_str_radix(port, 16).ok()?,
            id: words.get(9)?.parse().ok()?,
            is_public: !is_local,
        })
    }
}

fn owners() -> HashMap<u64, Vec<u32>> {
    let mut owners: HashMap<u64, Vec<u32>> = HashMap::new();
    for process in std::fs::read_dir("/proc").into_iter().flatten().flatten() {
        let Some(number) = process.file_name().to_str().and_then(|name| name.parse().ok()) else { continue };
        for socket in open_sockets(&process.path()) {
            let processes = owners.entry(socket).or_default();
            if !processes.contains(&number) {
                processes.push(number);
            }
        }
    }
    owners
}

fn open_sockets(process: &Path) -> Vec<u64> {
    let files = std::fs::read_dir(process.join("fd")).into_iter().flatten().flatten();
    let targets = files.filter_map(|file| std::fs::read_link(file.path()).ok());
    targets.filter_map(|target| target.to_str()?.strip_prefix("socket:[")?.strip_suffix(']')?.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::Socket;

    #[test]
    fn reads_open_ports() {
        let line = |address: &str, state: &str| {
            format!("0: {address}:0BB8 00000000:0000 {state} 00000000:00000000 00:00000000 00000000 1000 0 4242 1")
        };
        let read = |address, state| Socket::read(&line(address, state));
        assert_eq!(read("0100007F", "0A"), Some(Socket { port: 3000, id: 4242, is_public: false }));
        assert!(read("00000000", "0A").unwrap().is_public);
        assert!(!read("00000000000000000000000001000000", "0A").unwrap().is_public);
        assert_eq!(read("0100007F", "01"), None);
        assert_eq!(Socket::read("  sl  local_address rem_address   st tx_queue"), None);
    }
}
