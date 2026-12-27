use gpui_kit::Keystroke;

#[derive(PartialEq, Debug)]
pub enum Input {
    Cancel,
    Remove,
    TooSimple,
    Keys(String),
}

pub fn read(stroke: &Keystroke) -> Input {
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
