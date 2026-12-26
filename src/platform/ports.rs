#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Port {
    pub number: u16,
    pub process: Option<u32>,
    pub is_public: bool,
}

pub fn open_ports() -> Vec<Port> {
    let mut ports = listening();
    ports.sort_by_key(|port| (port.number, port.process, !port.is_public));
    ports.dedup_by_key(|port| (port.number, port.process));
    ports
}

#[cfg(not(windows))]
use crate::platform::linux::ports::listening;

#[cfg(windows)]
fn listening() -> Vec<Port> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID};
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};

    let number = |port: u32| u16::from_be(port as u16);
    let old = rows::<MIB_TCPROW_OWNER_PID>(AF_INET).into_iter().map(|row| Port {
        number: number(row.dwLocalPort),
        process: Some(row.dwOwningPid),
        is_public: row.dwLocalAddr.to_ne_bytes()[0] != 127,
    });
    let new = rows::<MIB_TCP6ROW_OWNER_PID>(AF_INET6).into_iter().map(|row| Port {
        number: number(row.dwLocalPort),
        process: Some(row.dwOwningPid),
        is_public: !std::net::Ipv6Addr::from(row.ucLocalAddr).is_loopback(),
    });
    old.chain(new).collect()
}

#[cfg(windows)]
fn rows<Row: Copy>(family: u16) -> Vec<Row> {
    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::NetworkManagement::IpHelper::{GetExtendedTcpTable, TCP_TABLE_OWNER_PID_LISTENER};

    const SPACE: usize = 64 * 1024;
    const FIRST: usize = size_of::<u32>();

    let mut table = vec![0u32; SPACE];
    let mut size = size_of_val(table.as_slice()) as u32;
    let target = table.as_mut_ptr().cast();
    let result = unsafe { GetExtendedTcpTable(target, &mut size, 0, family.into(), TCP_TABLE_OWNER_PID_LISTENER, 0) };
    if result != NO_ERROR {
        return Vec::new();
    }
    let count = (table[0] as usize).min((size_of_val(table.as_slice()) - FIRST) / size_of::<Row>());
    let first = unsafe { table.as_ptr().cast::<u8>().add(FIRST).cast::<Row>() };
    (0..count).map(|at| unsafe { first.add(at).read_unaligned() }).collect()
}

#[cfg(test)]
mod tests {
    use super::open_ports;

    #[test]
    fn finds_an_open_port() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let number = listener.local_addr().unwrap().port();
        let port = open_ports().into_iter().find(|port| port.number == number).unwrap();
        assert_eq!((port.process, port.is_public), (Some(std::process::id()), false));
    }
}
