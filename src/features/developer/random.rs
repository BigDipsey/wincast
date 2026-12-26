use uuid::Uuid;

const LETTERS: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789!#$%&*+-=?@_";
const GROUPS: [fn(&u8) -> bool; 4] =
    [u8::is_ascii_lowercase, u8::is_ascii_uppercase, u8::is_ascii_digit, u8::is_ascii_punctuation];
const USUAL_LENGTH: usize = 20;
const LENGTHS: std::ops::RangeInclusive<usize> = 8..=128;

pub fn uuid(text: &str) -> Option<String> {
    text.is_empty().then(|| Uuid::new_v4().to_string())
}

pub fn sorted_uuid(text: &str) -> Option<String> {
    text.is_empty().then(|| Uuid::now_v7().to_string())
}

pub fn password(text: &str) -> Option<String> {
    let length = text.trim().parse().ok().filter(|length| LENGTHS.contains(length)).unwrap_or(USUAL_LENGTH);
    loop {
        let password: Vec<u8> = (0..length).map(|_| letter()).collect::<Option<_>>()?;
        if GROUPS.iter().all(|group| password.iter().any(group)) {
            return String::from_utf8(password).ok();
        }
    }
}

fn letter() -> Option<u8> {
    let fair = u8::MAX as usize / LETTERS.len() * LETTERS.len();
    loop {
        let mut byte = [0];
        getrandom::fill(&mut byte).ok()?;
        if usize::from(byte[0]) < fair {
            return Some(LETTERS[usize::from(byte[0]) % LETTERS.len()]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_strong_passwords() {
        assert_eq!(password("").unwrap().len(), USUAL_LENGTH);
        assert_eq!(password("32").unwrap().len(), 32);
        assert_eq!(password("3").unwrap().len(), USUAL_LENGTH);
        assert_ne!(password(""), password(""));
    }

    #[test]
    fn makes_new_ids() {
        assert_eq!(uuid("").unwrap().len(), 36);
        assert_ne!(uuid(""), uuid(""));
        assert!(sorted_uuid("").unwrap().as_bytes()[14] == b'7');
    }
}
