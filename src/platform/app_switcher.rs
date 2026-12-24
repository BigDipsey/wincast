use std::path::Path;
use std::rc::Rc;

pub trait AppSwitcher {
    fn switch_to(&self, shortcut: &Path) -> bool;
}

pub fn app_switcher() -> Rc<dyn AppSwitcher> {
    #[cfg(windows)]
    return Rc::new(WindowsApps);
    #[cfg(not(windows))]
    return Rc::new(Unsupported);
}

#[cfg(windows)]
struct WindowsApps;

#[cfg(windows)]
impl AppSwitcher for WindowsApps {
    fn switch_to(&self, shortcut: &Path) -> bool {
        unsafe {
            find::program(shortcut).and_then(|program| find::window(&program)).is_some_and(|window| find::show(window))
        }
    }
}

#[cfg(not(windows))]
struct Unsupported;

#[cfg(not(windows))]
impl AppSwitcher for Unsupported {
    fn switch_to(&self, _: &Path) -> bool {
        false
    }
}

#[cfg(windows)]
mod find {
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile, STGM_READ};
    use windows::Win32::System::Threading::*;
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{BOOL, HSTRING, Interface, PWSTR};

    fn text(buffer: &[u16]) -> String {
        let end = buffer.iter().position(|letter| *letter == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..end])
    }

    pub unsafe fn program(shortcut: &Path) -> Option<String> {
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            link.cast::<IPersistFile>().ok()?.Load(&HSTRING::from(shortcut), STGM_READ).ok()?;
            let (mut path, mut arguments) = ([0u16; 1024], [0u16; 1024]);
            link.GetPath(&mut path, std::ptr::null_mut(), 0).ok()?;
            link.GetArguments(&mut arguments).ok()?;
            super::real_program(&text(&path), &text(&arguments))
        }
    }

    struct Search {
        program: String,
        found: Option<HWND>,
    }

    pub unsafe fn window(program: &str) -> Option<HWND> {
        let mut search = Search { program: program.to_string(), found: None };
        let _ = unsafe { EnumWindows(Some(check), LPARAM(&mut search as *mut Search as isize)) };
        search.found
    }

    unsafe extern "system" fn check(window: HWND, search: LPARAM) -> BOOL {
        unsafe {
            let search = &mut *(search.0 as *mut Search);
            if is_normal(window) && program_of(window).is_some_and(|path| super::same_program(&path, &search.program)) {
                search.found = Some(window);
                return false.into();
            }
        }
        true.into()
    }

    unsafe fn is_normal(window: HWND) -> bool {
        unsafe {
            let is_extra = GetWindow(window, GW_OWNER).is_ok_and(|owner| !owner.is_invalid());
            let is_tool = GetWindowLongW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            if !IsWindowVisible(window).as_bool() || is_extra || is_tool || GetWindowTextLengthW(window) == 0 {
                return false;
            }
            let mut hidden = 0u32;
            let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, &mut hidden as *mut u32 as *mut _, 4);
            let mut class = [0u16; 64];
            GetClassNameW(window, &mut class);
            hidden == 0 && text(&class) != "Progman"
        }
    }

    unsafe fn program_of(window: HWND) -> Option<String> {
        unsafe {
            let mut id = 0;
            GetWindowThreadProcessId(window, Some(&mut id));
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
            let mut path = [0u16; 1024];
            let mut length = path.len() as u32;
            let result = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
            let _ = CloseHandle(process);
            result.ok()?;
            Some(text(&path).to_lowercase())
        }
    }

    pub unsafe fn show(window: HWND) -> bool {
        unsafe {
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            SetForegroundWindow(window).as_bool()
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn real_program(path: &str, arguments: &str) -> Option<String> {
    let path = path.to_lowercase();
    let arguments = arguments.trim().to_lowercase();
    if !path.ends_with(".exe") {
        return None;
    }
    if arguments.is_empty() {
        return Some(path);
    }
    let program = arguments.strip_prefix("--processstart ")?.split_whitespace().next()?;
    let folder = path.strip_suffix("update.exe")?;
    Some(format!("{folder}*\\{}", program.trim_matches('"')))
}

#[cfg_attr(not(windows), allow(dead_code))]
fn same_program(path: &str, wanted: &str) -> bool {
    match wanted.split_once('*') {
        Some((start, end)) => path.starts_with(start) && path.ends_with(end),
        None => path == wanted,
    }
}

#[cfg(test)]
mod tests {
    use super::{real_program, same_program};

    #[test]
    fn finds_the_program() {
        let chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        assert!(same_program(&chrome.to_lowercase(), &real_program(chrome, "").unwrap()));
        assert_eq!(real_program(chrome, "--app=https://example.com"), None);
        let discord =
            real_program(r"C:\Users\E\AppData\Local\Discord\Update.exe", "--processStart Discord.exe").unwrap();
        assert!(same_program(r"c:\users\e\appdata\local\discord\app-1.0.9\discord.exe", &discord));
        assert!(!same_program(r"c:\users\e\appdata\local\slack\app-4\slack.exe", &discord));
    }
}
