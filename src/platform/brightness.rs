use windows_sys::Win32::Devices::Display::*;
use windows_sys::Win32::Graphics::Gdi::HMONITOR;

use super::command::output_of;
use super::screens::screens;
use crate::platform::Level;

const PANEL: &str = "Get-CimInstance -Namespace root/WMI -ErrorAction Stop -ClassName";

pub fn set_brightness(level: Level) -> Result<(), String> {
    let changed = screens().into_iter().map(|screen| change_monitors(screen, level)).sum::<usize>();
    match change_panel(level) {
        Err(_) if changed == 0 => Err("No display allows to change its brightness".to_string()),
        _ => Ok(()),
    }
}

fn change_monitors(screen: HMONITOR, level: Level) -> usize {
    let mut count = 0;
    if unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(screen, &mut count) } == 0 {
        return 0;
    }
    let mut monitors = vec![PHYSICAL_MONITOR::default(); count as usize];
    if unsafe { GetPhysicalMonitorsFromHMONITOR(screen, count, monitors.as_mut_ptr()) } == 0 {
        return 0;
    }
    let changed = monitors.iter().filter(|monitor| change_monitor(monitor, level)).count();
    unsafe { DestroyPhysicalMonitors(count, monitors.as_ptr()) };
    changed
}

fn change_monitor(monitor: &PHYSICAL_MONITOR, level: Level) -> bool {
    let handle = monitor.hPhysicalMonitor;
    let (mut lowest, mut current, mut highest) = (0, 0, 0);
    if unsafe { GetMonitorBrightness(handle, &mut lowest, &mut current, &mut highest) } == 0 || highest <= lowest {
        return false;
    }
    let range = highest - lowest;
    let percent = level.after((current.saturating_sub(lowest) * 100 / range) as usize) as u32;
    unsafe { SetMonitorBrightness(handle, lowest + (range * percent).div_ceil(100)) != 0 }
}

fn change_panel(level: Level) -> Result<(), String> {
    let current = match level {
        Level::To(_) => 0,
        _ => run_script(&format!("({PANEL} WmiMonitorBrightness | Select-Object -First 1).CurrentBrightness"))?
            .trim()
            .parse()
            .map_err(|_| "The brightness is unknown")?,
    };
    let arguments = format!("@{{Timeout=[uint32]1;Brightness=[byte]{}}}", level.after(current));
    let set = "Invoke-CimMethod -MethodName WmiSetBrightness -ErrorAction Stop -Arguments";
    run_script(&format!("{PANEL} WmiMonitorBrightnessMethods | {set} {arguments}")).map(|_| ())
}

fn run_script(script: &str) -> Result<String, String> {
    output_of("powershell", &["-NoProfile", "-NonInteractive", "-Command", script])
}
