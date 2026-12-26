use super::system::output_of;

const CALL: [&str; 7] = [
    "call",
    "--session",
    "--dest=org.freedesktop.Notifications",
    "--object-path=/org/freedesktop/Notifications",
    "--method=org.freedesktop.Notifications.Notify",
    "--timeout=5",
    "--",
];
const HINTS: &str = "{'urgency': <byte 2>, 'sound-name': <'alarm-clock-elapsed'>}";

pub fn show(title: &str, text: &str) -> Result<(), String> {
    let (title, text) = (quoted(title), quoted(text));
    let message = ["'WinCast'", "0", "'wincast'", &title, &text, "[]", HINTS, "0"];
    output_of("gdbus", &[&CALL[..], &message].concat()).map(|_| ())
}

fn quoted(text: &str) -> String {
    let text: String = text.chars().filter(|letter| !letter.is_control()).collect();
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

#[cfg(test)]
mod tests {
    use super::quoted;

    #[test]
    fn keeps_names_in_their_quotes() {
        assert_eq!(quoted("Mum's \\ call"), "'Mum\\'s \\\\ call'");
    }
}
