use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

const UNUSED: Duration = Duration::from_secs(10);

static USES: AtomicU32 = AtomicU32::new(0);

pub fn keep_memory() {
    USES.fetch_add(1, Ordering::Relaxed);
}

pub fn free_memory_when_unused() {
    let uses = USES.fetch_add(1, Ordering::Relaxed) + 1;
    std::thread::spawn(move || {
        std::thread::sleep(UNUSED);
        if USES.load(Ordering::Relaxed) == uses {
            free_memory();
        }
    });
}

#[cfg(windows)]
fn free_memory() {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};

    unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}

#[cfg(all(not(windows), target_env = "gnu"))]
fn free_memory() {
    unsafe { libc::malloc_trim(0) };
}

#[cfg(not(any(windows, target_env = "gnu")))]
fn free_memory() {}
