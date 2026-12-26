use std::collections::HashSet;
use std::time::Instant;

use sysinfo::{DiskRefreshKind, Disks, Networks, System};

const READS_BETWEEN_DISKS: usize = 15;
const SMALLEST_DISK: u64 = 2_000_000_000;
const NOT_DISKS: [&str; 6] = ["overlay", "squashfs", "tmpfs", "devtmpfs", "ramfs", "iso9660"];

#[derive(Clone, Default)]
pub struct Disk {
    pub name: String,
    pub used: u64,
    pub total: u64,
}

#[derive(Clone, Default)]
pub struct DeviceUsage {
    pub cpu: f32,
    pub cpu_name: String,
    pub used_memory: u64,
    pub total_memory: u64,
    pub disks: Vec<Disk>,
    pub received: u64,
    pub sent: u64,
    pub uptime: u64,
}

pub struct DeviceReader {
    system: System,
    networks: Networks,
    disks: Disks,
    last: Instant,
    reads: usize,
}

impl DeviceReader {
    pub fn new() -> Option<Self> {
        let disks = Disks::new_with_refreshed_list_specifics(DiskRefreshKind::nothing().with_storage()).ok()?;
        let networks = Networks::new_with_refreshed_list().ok()?;
        let mut system = System::new().ok()?;
        system.refresh_cpu_usage();
        Some(DeviceReader { system, networks, disks, last: Instant::now(), reads: 0 })
    }

    pub fn read(&mut self) -> DeviceUsage {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(true);
        self.reads += 1;
        if self.reads.is_multiple_of(READS_BETWEEN_DISKS) {
            self.disks.refresh_specifics(true, DiskRefreshKind::nothing().with_storage());
        }
        let seconds = self.last.elapsed().as_secs_f64().max(0.1);
        self.last = Instant::now();
        let traffic = self.networks.iter().filter(|(name, _)| *name != "lo");
        let traffic = traffic.map(|(_, network)| (network.received(), network.transmitted()));
        let (received, sent) = traffic.max_by_key(|(received, sent)| received + sent).unwrap_or_default();
        let per_second = |bytes: u64| (bytes as f64 / seconds) as u64;
        DeviceUsage {
            cpu: self.system.global_cpu_usage().clamp(0., 100.),
            cpu_name: self.system.cpus().first().map(|cpu| cpu.brand().trim().to_string()).unwrap_or_default(),
            used_memory: self.system.used_memory(),
            total_memory: self.system.total_memory(),
            disks: disks(&self.disks),
            received: per_second(received),
            sent: per_second(sent),
            uptime: System::uptime().unwrap_or_default(),
        }
    }
}

fn disks(disks: &Disks) -> Vec<Disk> {
    let mut seen = HashSet::new();
    let mut found: Vec<&sysinfo::Disk> = disks.iter().filter(|disk| is_real(disk)).collect();
    found.sort_by_key(|disk| disk.mount_point().as_os_str().len());
    found.retain(|disk| seen.insert((disk.name().to_os_string(), disk.total_space())));
    let disk = |disk: &sysinfo::Disk| Disk {
        name: disk.mount_point().to_string_lossy().into_owned(),
        used: disk.total_space().saturating_sub(disk.available_space()),
        total: disk.total_space(),
    };
    found.into_iter().map(disk).collect()
}

fn is_real(disk: &sysinfo::Disk) -> bool {
    let system = disk.file_system().to_string_lossy().to_lowercase();
    let is_mounted_service = system.starts_with("fuse.");
    disk.total_space() >= SMALLEST_DISK && !is_mounted_service && !NOT_DISKS.contains(&system.as_str())
}

#[cfg(test)]
mod tests {
    use super::DeviceReader;

    #[test]
    fn reads_the_device() {
        let usage = DeviceReader::new().unwrap().read();
        assert!(usage.used_memory > 0 && usage.used_memory <= usage.total_memory);
        assert!((0. ..=100.).contains(&usage.cpu) && usage.uptime > 0);
    }
}
