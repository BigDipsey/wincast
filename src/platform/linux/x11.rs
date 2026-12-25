use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use x11rb::connection::Connection;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::*;
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as _;

const FROM_A_PAGER: u32 = 2;

pub struct Desktop {
    pub server: RustConnection,
    pub root: Window,
    atoms: Mutex<HashMap<&'static str, Atom>>,
}

pub fn desktop() -> Option<&'static Desktop> {
    static DESKTOP: OnceLock<Option<Desktop>> = OnceLock::new();
    DESKTOP.get_or_init(Desktop::connect).as_ref()
}

impl Desktop {
    pub fn connect() -> Option<Self> {
        let (server, screen) = x11rb::connect(None).ok()?;
        let root = server.setup().roots[screen].root;
        Some(Desktop { server, root, atoms: Mutex::default() })
    }

    pub fn atom(&self, name: &'static str) -> Result<Atom, ReplyError> {
        if let Some(atom) = self.atoms.lock().ok().and_then(|atoms| atoms.get(name).copied()) {
            return Ok(atom);
        }
        let atom = self.server.intern_atom(false, name.as_bytes())?.reply()?.atom;
        if let Ok(mut atoms) = self.atoms.lock() {
            atoms.insert(name, atom);
        }
        Ok(atom)
    }

    pub fn numbers(&self, window: Window, name: &'static str) -> Vec<u32> {
        let read = || {
            let property =
                self.server.get_property(false, window, self.atom(name)?, AtomEnum::ANY, 0, 4096)?.reply()?;
            Ok::<_, ReplyError>(property.value32().map(Iterator::collect).unwrap_or_default())
        };
        read().unwrap_or_default()
    }

    pub fn set_atoms(&self, window: Window, name: &'static str, values: &[&'static str]) -> Result<(), ReplyError> {
        let values = values.iter().map(|value| self.atom(value)).collect::<Result<Vec<_>, _>>()?;
        self.server.change_property32(PropMode::REPLACE, window, self.atom(name)?, AtomEnum::ATOM, &values)?.check()
    }

    pub fn class_names(&self, window: Window) -> Vec<String> {
        let read =
            || self.server.get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256).ok()?.reply().ok();
        let value = read().map(|property| property.value).unwrap_or_default();
        value.split(|byte| *byte == 0).map(|name| String::from_utf8_lossy(name).to_lowercase()).collect()
    }

    pub fn active_window(&self) -> Option<Window> {
        self.numbers(self.root, "_NET_ACTIVE_WINDOW").first().copied().filter(|window| *window != 0)
    }

    pub fn has_window_manager(&self) -> bool {
        !self.numbers(self.root, "_NET_SUPPORTING_WM_CHECK").is_empty()
    }

    pub fn activate(&self, window: Window) -> Result<(), ReplyError> {
        self.send(window, "_NET_ACTIVE_WINDOW", [FROM_A_PAGER, 0, 0, 0, 0])
    }

    pub fn send(&self, window: Window, message: &'static str, data: [u32; 5]) -> Result<(), ReplyError> {
        let event = ClientMessageEvent::new(32, window, self.atom(message)?, data);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        self.server.send_event(false, self.root, mask, event)?.check()
    }
}
