use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt as _, KEY_PRESS_EVENT, KEY_RELEASE_EVENT, Keycode};
use x11rb::protocol::xtest::ConnectionExt as _;

use super::system::output_of;
use super::x11::{Desktop, desktop};

const CONTROL: u32 = 0xffe3;
const SHIFT: u32 = 0xffe1;
const LETTER_V: u32 = 0x76;
const OTHER_MODIFIERS: [u32; 6] = [0xffe1, 0xffe2, 0xffe9, 0xffea, 0xffeb, 0xffec];
const TERMINALS: [&str; 10] = [
    "gnome-terminal-server",
    "org.gnome.ptyxis",
    "org.gnome.console",
    "konsole",
    "kitty",
    "alacritty",
    "xfce4-terminal",
    "tilix",
    "terminator",
    "com.mitchellh.ghostty",
];
const WAYLAND_PASTE: [&str; 5] = ["-M", "ctrl", "v", "-m", "ctrl"];
const PAUSE: Duration = Duration::from_millis(150);

static PREVIOUS: AtomicU32 = AtomicU32::new(0);

pub fn remember_window() {
    let Some(desktop) = desktop() else { return };
    let is_own = |window| desktop.numbers(window, "_NET_WM_PID").first() == Some(&std::process::id());
    let window = desktop.active_window().unwrap_or(0);
    if window == 0 || !is_own(window) {
        PREVIOUS.store(window, Ordering::Relaxed);
    }
}

pub fn previous_window() -> Option<u32> {
    let window = PREVIOUS.load(Ordering::Relaxed);
    let is_open = || desktop()?.server.get_window_attributes(window).ok()?.reply().ok();
    (window != 0 && is_open().is_some()).then_some(window)
}

pub fn paste() {
    std::thread::spawn(|| {
        std::thread::sleep(PAUSE);
        let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty());
        if is_wayland && output_of("wtype", &WAYLAND_PASTE).is_ok() {
            return;
        }
        let Some(desktop) = desktop() else { return };
        if let Some(window) = previous_window() {
            let _ = desktop.activate(window);
            std::thread::sleep(PAUSE);
        }
        let is_terminal = desktop
            .active_window()
            .is_some_and(|window| desktop.class_names(window).iter().any(|class| TERMINALS.contains(&class.as_str())));
        if press_paste(desktop, is_terminal).is_none() {
            eprintln!("could not press Ctrl+V");
        }
    });
}

fn press_paste(desktop: &Desktop, is_terminal: bool) -> Option<()> {
    let keys = Keys::read(desktop)?;
    let held = desktop.server.query_keymap().ok()?.reply().ok()?.keys;
    let is_held = |code: &Keycode| held[*code as usize / 8] & (1 << (code % 8)) != 0;
    for code in OTHER_MODIFIERS.iter().filter_map(|symbol| keys.code(*symbol)).filter(is_held) {
        press(desktop, code, false)?;
    }
    let symbols: &[u32] = if is_terminal { &[CONTROL, SHIFT, LETTER_V] } else { &[CONTROL, LETTER_V] };
    let codes = symbols.iter().map(|symbol| keys.code(*symbol)).collect::<Option<Vec<_>>>()?;
    for code in &codes {
        press(desktop, *code, true)?;
    }
    for code in codes.iter().rev() {
        press(desktop, *code, false)?;
    }
    desktop.server.flush().ok()
}

fn press(desktop: &Desktop, code: Keycode, is_down: bool) -> Option<()> {
    let event = if is_down { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT };
    desktop.server.xtest_fake_input(event, code, 0, desktop.root, 0, 0, 0).ok()?.check().ok()
}

struct Keys {
    first: Keycode,
    per_code: usize,
    symbols: Vec<u32>,
}

impl Keys {
    fn read(desktop: &Desktop) -> Option<Self> {
        let setup = desktop.server.setup();
        let (first, count) = (setup.min_keycode, setup.max_keycode - setup.min_keycode + 1);
        let mapping = desktop.server.get_keyboard_mapping(first, count).ok()?.reply().ok()?;
        Some(Keys { first, per_code: mapping.keysyms_per_keycode.into(), symbols: mapping.keysyms })
    }

    fn code(&self, symbol: u32) -> Option<Keycode> {
        let at = self.symbols.iter().position(|known| *known == symbol)?;
        Some(self.first + (at / self.per_code) as Keycode)
    }
}
