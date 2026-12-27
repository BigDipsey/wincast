use gpui_kit::Context;

use super::{Clipboard, SETTING, text};
use crate::core::{Item, Kind, Launcher, Page, Trailing};
use crate::ui::theme::CYAN;

pub const NAME: &str = "Encodings";

const EXAMPLE: &str = "Hello";

type Convert = fn(&str) -> Option<String>;

const DECODED: [(&str, Convert); 3] =
    [("From Base64", text::from_base64), ("From URL", text::from_url), ("From Hex", text::from_hex)];
const ENCODED: [(&str, Convert); 8] = [
    ("Base64", text::to_base64),
    ("Base64 for URLs", text::to_url_base64),
    ("URL", text::to_url),
    ("Hex", text::to_hex),
    ("Binary", text::to_binary),
    ("HTML", text::to_html),
    ("Unicode", text::to_unicode),
    ("ROT13", text::rot13),
];
const HASHES: [(&str, Convert); 5] = [
    ("MD5", text::md5),
    ("SHA-1", text::sha1),
    ("SHA-256", text::sha256),
    ("SHA-384", text::sha384),
    ("SHA-512", text::sha512),
];

pub struct EncodingPage(pub Clipboard);

impl Page for EncodingPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefixes(&self) -> &'static [&'static str] {
        &["enc "]
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn placeholder(&self) -> &'static str {
        "Type your text to see it in every encoding..."
    }

    fn follows_background_changes(&self) -> bool {
        false
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        let copied = if query.is_empty() { self.0.text(cx) } else { String::new() };
        table(query, copied.trim())
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        self.0.forget();
    }
}

fn table(query: &str, copied: &str) -> Vec<Item> {
    if query.is_empty() && !copied.is_empty() {
        let decoded = rows("Copied Text Decoded", "type", &DECODED, copied);
        let encoded = rows("Copied Text as Encoding", "binary", &ENCODED, copied);
        return decoded.chain(encoded).chain(rows("Copied Text as Hash", "hash", &HASHES, copied)).collect();
    }
    if query.is_empty() {
        let example = rows("Example: Hello as encoding", "binary", &ENCODED, EXAMPLE);
        return example.chain(rows("Example: Hello as hash", "hash", &HASHES, EXAMPLE)).collect();
    }
    let decoded = rows("Decoded", "type", &DECODED, query);
    decoded.chain(rows("Encodings", "binary", &ENCODED, query)).chain(rows("Hashes", "hash", &HASHES, query)).collect()
}

fn rows<'a>(
    section: &'static str,
    icon: &'static str,
    list: &'a [(&'static str, Convert)],
    text: &'a str,
) -> impl Iterator<Item = Item> + 'a {
    list.iter().filter_map(move |(name, convert)| {
        Some(Item {
            section,
            icon: (icon, CYAN),
            description: convert(text)?,
            trailing: Trailing::Value,
            can_have_hotkey: false,
            ..Item::new(Kind::Tool, *name, *name)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::table;

    #[test]
    fn shows_the_text_in_every_encoding() {
        let find = |query: &str, name: &str| table(query, "").into_iter().find(|row| row.name == name);
        assert_eq!(find("hallo", "Base64").unwrap().description, "aGFsbG8=");
        assert!(find("hallo", "From Base64").is_none());
        assert_eq!(find("aGFsbG8=", "From Base64").unwrap().description, "hallo");
        assert_eq!((table("", "").len(), table("hallo", "").len()), (13, 13));
        assert_eq!(table("", "aGFsbG8=")[0].description, "hallo");
    }
}
