#[cfg(any(windows, test))]
const QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];

pub fn shell_quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

#[cfg(any(windows, test))]
pub fn powershell_quoted(text: &str) -> String {
    let letters = text.chars().flat_map(|letter| [Some(letter), QUOTES.contains(&letter).then_some(letter)]);
    format!("'{}'", letters.flatten().collect::<String>())
}

#[cfg(windows)]
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use super::{powershell_quoted, shell_quoted};

    #[test]
    fn keeps_quotes_inside_the_text() {
        assert_eq!(shell_quoted("it's"), "'it'\\''s'");
        assert_eq!(powershell_quoted("it's \u{2019}"), "'it''s \u{2019}\u{2019}'");
    }
}
