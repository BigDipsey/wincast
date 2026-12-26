use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, Signal, System, UpdateKind};

const CHECKS: usize = 25;
const CHECK_PAUSE: Duration = Duration::from_millis(100);
const NOT_ALLOWED: &str = "WinCast is not allowed to end it";
const STILL_RUNNING: &str = if cfg!(windows) { "It did not end" } else { "It did not end. Try Force Kill" };

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ProcessId {
    pub number: u32,
    pub started: u64,
}

#[derive(Clone)]
pub struct Process {
    pub id: ProcessId,
    pub parent: Option<u32>,
    pub name: String,
    pub command: Vec<String>,
    pub path: Option<PathBuf>,
    pub folder: Option<PathBuf>,
    pub memory: u64,
    pub cpu: f32,
}

#[derive(Default)]
pub struct ProcessReader(Option<System>);

impl ProcessReader {
    pub fn read(&mut self) -> Vec<Process> {
        if self.0.is_none() {
            self.0 = System::new().ok();
        }
        let Some(system) = &mut self.0 else { return Vec::new() };
        let once = UpdateKind::OnlyIfNotSet;
        let kind = ProcessRefreshKind::nothing().with_cpu().with_memory().with_cmd(once).with_exe(once).with_cwd(once);
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind.without_tasks());
        let cores = std::thread::available_parallelism().map_or(1, usize::from) as f32;
        system.processes().values().filter(|process| !is_part_of_system(process)).map(|it| read(it, cores)).collect()
    }
}

fn is_part_of_system(process: &sysinfo::Process) -> bool {
    process.thread_kind().is_some() || (process.memory() == 0 && process.cmd().is_empty())
}

fn read(process: &sysinfo::Process, cores: f32) -> Process {
    let path = process.exe().filter(|path| !path.as_os_str().is_empty()).map(Path::to_path_buf);
    Process {
        id: id_of(process),
        parent: process.parent().map(Pid::as_u32),
        name: full_name(&process.name().to_string_lossy(), path.as_deref()),
        command: process.cmd().iter().map(|word| word.to_string_lossy().into_owned()).collect(),
        path,
        folder: process.cwd().map(Path::to_path_buf),
        memory: process.memory(),
        cpu: process.cpu_usage() / cores,
    }
}

fn id_of(process: &sysinfo::Process) -> ProcessId {
    ProcessId { number: process.pid().as_u32(), started: process.start_time() }
}

fn full_name(name: &str, path: Option<&Path>) -> String {
    let file = path.and_then(Path::file_name).map(OsStr::to_string_lossy).unwrap_or_default();
    let name = if file.starts_with(name) { &file } else { name };
    let end = name.len().saturating_sub(4);
    match name.get(end..) {
        Some(ending) if ending.eq_ignore_ascii_case(".exe") && end > 0 => name[..end].to_string(),
        _ => name.to_string(),
    }
}

pub fn end_processes(ids: &[ProcessId], is_forced: bool) -> Result<(), String> {
    let mut was_sent = false;
    let system = find(ids)?;
    for process in running(&system, ids) {
        let signal = if is_forced { Signal::Kill } else { Signal::Term };
        was_sent |= process.kill_with(signal).unwrap_or_else(|| process.kill());
    }
    for _ in 0..CHECKS {
        if running(&find(ids)?, ids).next().is_none() {
            return Ok(());
        }
        if !was_sent {
            return Err(NOT_ALLOWED.to_string());
        }
        std::thread::sleep(CHECK_PAUSE);
    }
    Err(STILL_RUNNING.to_string())
}

fn find(ids: &[ProcessId]) -> Result<System, String> {
    let numbers: Vec<Pid> = ids.iter().map(|id| Pid::from_u32(id.number)).collect();
    let mut system = System::new().map_err(|error| error.to_string())?;
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&numbers), true, ProcessRefreshKind::nothing());
    Ok(system)
}

fn running<'a>(system: &'a System, ids: &'a [ProcessId]) -> impl Iterator<Item = &'a sysinfo::Process> {
    let found = ids.iter().filter_map(|id| system.process(Pid::from_u32(id.number)).filter(|it| id_of(it) == *id));
    found.filter(|process| !matches!(process.status(), ProcessStatus::Zombie | ProcessStatus::Dead))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_whole_name() {
        assert_eq!(
            full_name("gnome-terminal-", Some(Path::new("/usr/lib/gnome-terminal-server"))),
            "gnome-terminal-server"
        );
        assert_eq!(full_name("Code.exe", None), "Code");
        assert_eq!(full_name("node", Some(Path::new("/usr/bin/python3"))), "node");
    }

    #[test]
    #[cfg(unix)]
    fn ends_only_the_process_it_was_asked_for() {
        let mut child = std::process::Command::new("sleep").arg("60").spawn().unwrap();
        let id =
            ProcessReader::default().read().into_iter().map(|it| it.id).find(|id| id.number == child.id()).unwrap();
        let other = ProcessId { started: id.started + 5, ..id };
        assert_eq!(end_processes(&[other], true), Ok(()));
        assert!(child.try_wait().unwrap().is_none());
        assert_eq!(end_processes(&[id], false), Ok(()));
        assert!(!child.wait().unwrap().success());
    }
}
