use std::collections::HashMap;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::platform::Signal;
use crate::storage::{load_hotkeys, save_hotkeys};

pub const LAUNCHER: &str = "WinCast";

pub fn send_hotkeys(signals: async_channel::Sender<Signal>) {
    #[cfg(windows)]
    crate::platform::win_key::send_win_key(signals.clone());
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state == HotKeyState::Pressed {
            let _ = signals.try_send(Signal::Hotkey(event.id));
        }
    }));
}

pub fn pretty_keys(keys: &str) -> String {
    let words = keys.split('+').map(|word| match word.trim() {
        "super" => "Win".to_string(),
        word => {
            let mut letters = word.chars();
            letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
        }
    });
    words.collect::<Vec<_>>().join(" + ")
}

pub struct Hotkeys {
    manager: Option<GlobalHotKeyManager>,
    list: Vec<(String, String)>,
    registered: Vec<HotKey>,
    names: HashMap<u32, String>,
    default: &'static str,
}

impl Hotkeys {
    pub fn load() -> Self {
        let mut keys = Hotkeys {
            manager: GlobalHotKeyManager::new().ok(),
            list: load_hotkeys(),
            registered: Vec::new(),
            names: HashMap::new(),
            default: "",
        };
        keys.register();
        keys
    }

    pub fn of(&self, app: &str) -> Option<&str> {
        let chosen = self.list.iter().find(|(_, name)| name.eq_ignore_ascii_case(app)).map(|(keys, _)| keys.as_str());
        chosen.or_else(|| (app == LAUNCHER && !self.default.is_empty()).then_some(self.default))
    }

    pub fn name(&self, id: u32) -> Option<&str> {
        self.names.get(&id).map(String::as_str)
    }

    pub fn pause(&mut self) {
        if let Some(manager) = &self.manager {
            for hotkey in self.registered.drain(..) {
                let _ = manager.unregister(hotkey);
            }
        }
        self.names.clear();
    }

    pub fn set(&mut self, app: &str, keys: Option<String>) -> Result<(), String> {
        self.pause();
        let new = keys.as_ref().and_then(|keys| keys.parse::<HotKey>().ok());
        if let Some(keys) = &keys {
            let Some(hotkey) = new else {
                self.register();
                return Err(format!("{keys} is not supported"));
            };
            let free = self.manager.as_ref().is_some_and(|manager| manager.register(hotkey).is_ok());
            if !free {
                self.register();
                return Err(format!("{keys} is used by another program"));
            }
            let _ = self.manager.as_ref().map(|manager| manager.unregister(hotkey));
        }
        self.list.retain(|(old, name)| {
            !name.eq_ignore_ascii_case(app) && (new.is_none() || old.parse::<HotKey>().ok() != new)
        });
        if let Some(keys) = keys {
            self.list.push((keys, app.to_string()));
        }
        save_hotkeys(&self.list);
        self.register();
        Ok(())
    }

    pub fn register(&mut self) {
        self.pause();
        let Some(manager) = &self.manager else { return };
        let mut add = |hotkey: HotKey, app: &str| {
            let ok = manager.register(hotkey).is_ok();
            if ok {
                self.registered.push(hotkey);
                self.names.insert(hotkey.id(), app.to_string());
            }
            ok
        };
        let mut launcher = false;
        for (keys, app) in &self.list {
            match keys.parse::<HotKey>() {
                Ok(hotkey) if add(hotkey, app) => launcher |= app == LAUNCHER,
                _ => eprintln!("Could not register hotkey {keys}"),
            }
        }
        if !launcher {
            for (keys, modifiers) in
                [("alt+space", Modifiers::ALT), ("ctrl+alt+space", Modifiers::CONTROL | Modifiers::ALT)]
            {
                if add(HotKey::new(Some(modifiers), Code::Space), LAUNCHER) {
                    self.default = keys;
                    break;
                }
            }
        }
    }
}
