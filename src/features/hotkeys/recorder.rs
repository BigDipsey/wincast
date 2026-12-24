use gpui_kit::{Context, Keystroke};

use crate::core::{KeyCapture, Kind, Launcher, Shared};
use crate::platform::Hotkeys;

pub struct Recorder {
    name: String,
    hotkeys: Shared<Hotkeys>,
}

#[derive(PartialEq, Debug)]
enum Input {
    Cancel,
    Remove,
    TooSimple,
    Keys(String),
}

impl Recorder {
    pub fn start(name: &str, hotkeys: Shared<Hotkeys>) -> Self {
        hotkeys.borrow_mut().pause();
        Recorder { name: name.to_string(), hotkeys }
    }

    pub fn hint(&self) -> String {
        format!("Press new keys for {}  \u{b7}  Backspace removes  \u{b7}  Esc cancels", self.name)
    }

    fn save(&self, keys: Option<String>, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
        let result = self.hotkeys.borrow_mut().set(&self.name, keys);
        launcher.refresh_and_select(|row| row.kind == Kind::Hotkey && row.name == self.name, cx);
        if let Err(error) = result {
            launcher.say(error, cx);
        }
    }
}

impl KeyCapture for Recorder {
    fn target(&self) -> &str {
        &self.name
    }

    fn key(&self, stroke: &Keystroke, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
        match read(stroke) {
            Input::Cancel => {
                launcher.stop_capture();
                cx.notify();
            }
            Input::TooSimple => launcher.say("Hold Ctrl, Alt or Win (or use F1-F12)  \u{b7}  Esc cancels", cx),
            Input::Remove => self.save(None, launcher, cx),
            Input::Keys(keys) => self.save(Some(keys), launcher, cx),
        }
    }

    fn stop(&self) {
        self.hotkeys.borrow_mut().register();
    }
}

fn read(stroke: &Keystroke) -> Input {
    let held = stroke.modifiers;
    let key = stroke.key.as_str();
    let is_plain = !(held.control || held.alt || held.platform);
    let is_function_key = key.len() > 1 && key.starts_with('f');
    match key {
        "escape" if is_plain => Input::Cancel,
        "backspace" | "delete" if is_plain => Input::Remove,
        _ if is_plain && !is_function_key => Input::TooSimple,
        _ => {
            let modifiers =
                [(held.control, "ctrl+"), (held.alt, "alt+"), (held.shift, "shift+"), (held.platform, "super+")];
            let names: String = modifiers.iter().filter(|(is_held, _)| *is_held).map(|(_, name)| *name).collect();
            Input::Keys(names + key)
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Keystroke;

    use super::Input;

    fn read(keys: &'static str) -> Input {
        super::read(&Keystroke::parse(keys).unwrap())
    }

    #[test]
    fn reads_key_presses() {
        assert_eq!(read("ctrl-alt-u"), Input::Keys("ctrl+alt+u".to_string()));
        assert_eq!(read("f5"), Input::Keys("f5".to_string()));
        assert_eq!(read("a"), Input::TooSimple);
        assert_eq!(read("escape"), Input::Cancel);
        assert_eq!(read("backspace"), Input::Remove);
    }
}
