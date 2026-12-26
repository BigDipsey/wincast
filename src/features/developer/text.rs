use base64::Engine;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use md5::Md5;
use sha2::{Digest, Sha256, Sha512};

use super::json;
use crate::features::web::encode;

pub fn to_base64(text: &str) -> Option<String> {
    given(text).map(|text| STANDARD.encode(text))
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
    fn hashes() {
        assert_eq!(md5("abc").as_deref(), Some("900150983cd24fb0d6963f7d28e17f72"));
        assert!(sha256("abc").unwrap().starts_with("ba7816bf8f01cfea"));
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
