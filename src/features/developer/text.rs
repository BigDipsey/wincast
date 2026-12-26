use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD};
use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha384, Sha512};

use super::json;
use crate::features::web::encode;

pub fn to_base64(text: &str) -> Option<String> {
    given(text).map(|text| STANDARD.encode(text))
}

pub fn to_url_base64(text: &str) -> Option<String> {
    given(text).map(|text| URL_SAFE_NO_PAD.encode(text))
}

pub fn from_base64(text: &str) -> Option<String> {
    let text: String = text.chars().filter(|letter| !letter.is_whitespace()).collect();
    let text = text.trim_end_matches('=').replace('-', "+").replace('_', "/");
    readable(STANDARD_NO_PAD.decode(text).ok()?)
}

pub fn to_url(text: &str) -> Option<String> {
    given(text).map(encode)
}

pub fn from_url(text: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let Some((first, after)) = rest.split_first() {
        let code = (*first == b'%').then(|| std::str::from_utf8(after.get(..2)?).ok()).flatten();
        match code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => {
                bytes.push(byte);
                rest = &after[2..];
            }
            None => {
                bytes.push(*first);
                rest = after;
            }
        }
    }
    readable(bytes).filter(|decoded| decoded != text)
}

pub fn to_hex(text: &str) -> Option<String> {
    given(text).map(|text| hex(text.as_bytes()))
}

pub fn from_hex(text: &str) -> Option<String> {
    let text: String = text.trim().trim_start_matches("0x").chars().filter(|letter| !letter.is_whitespace()).collect();
    if text.len() % 2 == 1 || !text.is_ascii() {
        return None;
    }
    let bytes = (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok());
    readable(bytes.collect::<Option<_>>()?)
}

pub fn to_binary(text: &str) -> Option<String> {
    given(text).map(|text| text.bytes().map(|byte| format!("{byte:08b}")).collect::<Vec<_>>().join(" "))
}

pub fn to_html(text: &str) -> Option<String> {
    let code = |letter: char| match letter {
        '&' => "&amp;".to_string(),
        '<' => "&lt;".to_string(),
        '>' => "&gt;".to_string(),
        '"' => "&quot;".to_string(),
        '\'' => "&#39;".to_string(),
        letter => letter.to_string(),
    };
    given(text).map(|text| text.chars().map(code).collect())
}

pub fn to_unicode(text: &str) -> Option<String> {
    given(text).map(|text| text.encode_utf16().map(|unit| format!("\\u{unit:04x}")).collect())
}

pub fn rot13(text: &str) -> Option<String> {
    let turn = |letter: char| {
        let first = if letter.is_ascii_lowercase() { b'a' } else { b'A' };
        if letter.is_ascii_alphabetic() { ((letter as u8 - first + 13) % 26 + first) as char } else { letter }
    };
    given(text).map(|text| text.chars().map(turn).collect())
}

pub fn sha1(text: &str) -> Option<String> {
    given(text).map(|text| hex(&Sha1::digest(text)))
}

pub fn sha384(text: &str) -> Option<String> {
    given(text).map(|text| hex(&Sha384::digest(text)))
}

pub fn sha256(text: &str) -> Option<String> {
    given(text).map(|text| hex(&Sha256::digest(text)))
}

pub fn sha512(text: &str) -> Option<String> {
    given(text).map(|text| hex(&Sha512::digest(text)))
}

pub fn md5(text: &str) -> Option<String> {
    given(text).map(|text| hex(&Md5::digest(text)))
}

pub fn read_token(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.trim().trim_start_matches("Bearer ").split('.').collect();
    let [head, content, _] = parts[..] else { return None };
    let read = |part| json::format(&from_base64(part)?);
    Some(format!("{}\n\n{}", read(head)?, read(content)?))
}

fn given(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn readable(bytes: Vec<u8>) -> Option<String> {
    let text = String::from_utf8(bytes).ok().filter(|text| !text.is_empty())?;
    text.chars().all(|letter| !letter.is_control() || letter.is_whitespace()).then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes() {
        assert_eq!(to_base64("Grüezi").as_deref(), Some("R3LDvGV6aQ=="));
        assert_eq!(from_base64("R3LDvGV6aQ").as_deref(), Some("Grüezi"));
        assert_eq!(from_base64("hello world!"), None);
        assert_eq!(from_url("a%20b%C3%BC%").as_deref(), Some("a bü%"));
        assert_eq!(from_url("nothing to do"), None);
    }

    #[test]
    fn writes_text_in_other_ways() {
        assert_eq!(to_hex("hé").as_deref(), Some("68c3a9"));
        assert_eq!((from_hex("0x68 c3a9").as_deref(), from_hex("68c"), from_hex("zz")), (Some("hé"), None, None));
        assert_eq!(to_binary("Hi").as_deref(), Some("01001000 01101001"));
        assert_eq!(to_html("<a & 'b'>").as_deref(), Some("&lt;a &amp; &#39;b&#39;&gt;"));
        assert_eq!(to_unicode("é!").as_deref(), Some("\\u00e9\\u0021"));
        assert_eq!((rot13("Hello!").as_deref(), rot13("Uryyb!").as_deref()), (Some("Uryyb!"), Some("Hello!")));
        assert_eq!(to_url_base64("??>").as_deref(), Some("Pz8-"));
    }

    #[test]
    fn hashes() {
        assert_eq!(md5("abc").as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        assert!(sha256("abc").unwrap().starts_with("ba7816bf8f01cfea"));
        assert!(sha1("abc").unwrap().starts_with("a9993e364706816a"));
        assert!(sha384("abc").unwrap().starts_with("cb00753f45a35e8b"));
        assert!(sha512("abc").unwrap().starts_with("ddaf35a193617aba"));
        assert_eq!(sha256(""), None);
    }

    #[test]
    fn reads_tokens() {
        let token = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJlbHZpcyJ9.c2lnbmF0dXJl";
        assert_eq!(read_token(token).unwrap(), "{\n  \"alg\": \"HS256\"\n}\n\n{\n  \"sub\": \"elvis\"\n}");
        assert_eq!(read_token("a.b.c"), None);
    }
}
