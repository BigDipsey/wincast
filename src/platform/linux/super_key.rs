use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use async_channel::Sender;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{ConnectionExt as _, Device, EventMask, KeyEventFlags, XIEventMask};
use x11rb::protocol::xproto::{ConnectionExt as _, KeyButMask};

use super::desktop_key::{can_take_key, give_key_back, take_key};
use super::system::is_wayland;
use super::x11::Desktop;
use crate::platform::Signal;
use crate::platform::win_key::Tap;

const SYMBOLS: [u32; 2] = [0xffeb, 0xffec];
const VERSION: (u16, u16) = (2, 2);
const REFUSED: &str = "Your desktop did not allow to watch the Super key";
const WAYLAND: &str = "Wayland blocks this. Add a shortcut in your desktop instead.";

static SIGNALS: OnceLock<Sender<Signal>> = OnceLock::new();
static WATCHER: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

pub fn send_win_key(signals: Sender<Signal>) {
    let _ = SIGNALS.set(signals);
}

pub fn win_key_help() -> &'static str {
    if is_wayland() {
        "Not possible on Wayland. Add a shortcut that runs wincast in the settings of your desktop instead."
    } else if can_take_key() {
        "Press the key on its own to open WinCast instead of your desktop's menu. Shortcuts like Super+E still work."
    } else {
        "Press the key on its own to open WinCast. If the menu of your desktop opens too, remove the key from it in the \
         settings of your desktop."
    }
}

pub fn set_win_key(on: bool) -> Result<(), String> {
    let mut watcher = WATCHER.lock().map_err(|_| REFUSED)?;
    if let Some(is_on) = watcher.take() {
        is_on.store(false, Ordering::Relaxed);
    }
    if !on {
        return give_key_back();
    }
    if is_wayland() {
        return Err(WAYLAND.to_string());
    }
    let keyboard = Keyboard::connect().ok_or(REFUSED)?;
    take_key()?;
    let is_on = Arc::new(AtomicBool::new(true));
    *watcher = Some(is_on.clone());
    std::thread::spawn(move || keyboard.watch(&is_on));
    Ok(())
}

struct Keyboard {
    desktop: Desktop,
    super_keys: Vec<u32>,
}

impl Keyboard {
    fn connect() -> Option<Self> {
        let desktop = Desktop::connect()?;
        let server = &desktop.server;
        server.xinput_xi_query_version(VERSION.0, VERSION.1).ok()?.reply().ok()?;
        let mask = XIEventMask::RAW_KEY_PRESS | XIEventMask::RAW_KEY_RELEASE | XIEventMask::RAW_BUTTON_PRESS;
        let masks = [EventMask { deviceid: Device::ALL_MASTER.into(), mask: vec![mask] }];
        server.xinput_xi_select_events(desktop.root, &masks).ok()?.check().ok()?;
        let super_keys = super_keys(&desktop)?;
        Some(Keyboard { desktop, super_keys })
    }

    fn watch(&self, is_on: &AtomicBool) {
        let mut tap = Tap::default();
        while let Ok(event) = self.desktop.server.wait_for_event() {
            if !is_on.load(Ordering::Relaxed) {
                return;
            }
            match event {
                Event::XinputRawKeyPress(key) => {
                    let is_repeated = key.flags.contains(KeyEventFlags::KEY_REPEAT);
                    tap = tap.down(self.super_keys.contains(&key.detail), is_repeated, self.has_modifier());
                }
                Event::XinputRawButtonPress(_) => tap = Tap::default(),
                Event::XinputRawKeyRelease(key) if tap.is_done(self.super_keys.contains(&key.detail)) => {
                    tap = Tap::default();
                    if let Some(signals) = SIGNALS.get() {
                        let _ = signals.try_send(Signal::WinKey);
                    }
                }
                _ => {}
            }
        }
    }

    fn has_modifier(&self) -> bool {
        let pointer =
            self.desktop.server.query_pointer(self.desktop.root).ok().and_then(|pointer| pointer.reply().ok());
        let modifiers = KeyButMask::SHIFT | KeyButMask::CONTROL | KeyButMask::MOD1;
        pointer.is_some_and(|pointer| pointer.mask.intersects(modifiers))
    }
}

fn super_keys(desktop: &Desktop) -> Option<Vec<u32>> {
    let (first, last) = (desktop.server.setup().min_keycode, desktop.server.setup().max_keycode);
    let mapping = desktop.server.get_keyboard_mapping(first, last - first + 1).ok()?.reply().ok()?;
    let codes = mapping.keysyms.chunks(usize::from(mapping.keysyms_per_keycode).max(1)).zip(u32::from(first)..);
    let keys: Vec<u32> = codes
        .filter(|(symbols, _)| symbols.iter().any(|symbol| SYMBOLS.contains(symbol)))
        .map(|(_, code)| code)
        .collect();
    (!keys.is_empty()).then_some(keys)
}
