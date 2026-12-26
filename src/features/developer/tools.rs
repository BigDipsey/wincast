use super::{json, random, text, time};

pub struct Tool {
    pub name: &'static str,
    pub icon: &'static str,
    pub words: &'static [&'static str],
    pub is_generator: bool,
    pub is_secret: bool,
    is_encoding: bool,
    pub needs: &'static str,
    pub run: fn(&str) -> Option<String>,
}

const fn generator(
    name: &'static str,
    icon: &'static str,
    words: &'static [&'static str],
    run: fn(&str) -> Option<String>,
) -> Tool {
    Tool { name, icon, words, is_generator: true, is_secret: false, is_encoding: false, needs: "", run }
}

const fn converter(
    name: &'static str,
    icon: &'static str,
    words: &'static [&'static str],
    needs: &'static str,
    run: fn(&str) -> Option<String>,
) -> Tool {
    Tool { name, icon, words, is_generator: false, is_secret: false, is_encoding: false, needs, run }
}

const fn encoding(
    name: &'static str,
    icon: &'static str,
    words: &'static [&'static str],
    needs: &'static str,
    run: fn(&str) -> Option<String>,
) -> Tool {
    Tool { is_encoding: true, ..converter(name, icon, words, needs, run) }
}

const TEXT: &str = "Copy some text first, or type it here.";
const JSON: &str = "Copy valid JSON first, or type it here.";

pub const TOOLS: [Tool; 19] = [
    generator("UUID", "hash", &["uuid", "guid"], random::uuid),
    generator("UUID v7", "hash", &["uuid7", "uuidv7"], random::sorted_uuid),
    Tool { is_secret: true, ..generator("Password", "key-round", &["password", "passwort", "pw"], random::password) },
    generator("Current Timestamp", "clock", &["timestamp", "unix"], time::now),
    converter("Format JSON", "braces", &["json"], JSON, json::format),
    converter("Shorten JSON", "braces", &["minify"], JSON, json::shorten),
    converter("Read JWT", "shield", &["jwt"], "Copy a JWT first, or type it here.", text::read_token),
    converter(
        "Timestamp to Date",
        "calendar",
        &["timestamp"],
        "Copy a timestamp like 1700000000 first.",
        time::to_date,
    ),
    converter("Date to Timestamp", "clock", &["date"], "Copy a date like 2026-12-26 15:30 first.", time::to_timestamp),
    encoding("Decode Base64", "binary", &["unbase64", "decode"], "Copy Base64 text first.", text::from_base64),
    encoding("Encode Base64", "binary", &["base64"], TEXT, text::to_base64),
    encoding("Encode Hex", "binary", &["hex"], TEXT, text::to_hex),
    encoding("Decode Hex", "binary", &["unhex"], "Copy hex text like 68656c6c6f first.", text::from_hex),
    encoding("Decode URL", "link", &["unurl"], "Copy a link with codes like %20 first.", text::from_url),
    encoding("Encode URL", "link", &["url"], TEXT, text::to_url),
    encoding("SHA-256", "hash", &["sha256", "sha", "hash"], TEXT, text::sha256),
    encoding("SHA-1", "hash", &["sha1"], TEXT, text::sha1),
    encoding("SHA-512", "hash", &["sha512"], TEXT, text::sha512),
    encoding("MD5", "hash", &["md5"], TEXT, text::md5),
];

pub struct Hit {
    pub tool: &'static Tool,
    pub input: String,
    pub result: Option<String>,
}

impl Hit {
    fn new(tool: &'static Tool, input: &str) -> Self {
        Hit { tool, input: input.to_string(), result: (tool.run)(input) }
    }
}

pub fn direct(query: &str) -> Option<Hit> {
    let query = query.trim();
    let (word, input) = query.split_once(char::is_whitespace).unwrap_or((query, ""));
    let word = word.to_lowercase();
    let mut hits =
        TOOLS.iter().filter(|tool| tool.words.contains(&word.as_str())).map(|tool| Hit::new(tool, input.trim()));
    hits.find(|hit| hit.result.is_some())
}

fn listed() -> impl Iterator<Item = &'static Tool> {
    TOOLS.iter().filter(|tool| !tool.is_encoding)
}

pub fn find(query: &str, clipboard: &str) -> Vec<Hit> {
    let query = query.trim();
    if query.is_empty() {
        let useful = listed().map(|tool| Hit::new(tool, if tool.is_generator { "" } else { clipboard }));
        return useful.filter(|hit| hit.result.is_some()).collect();
    }
    if let Some(hit) = direct(query).filter(|hit| hit.tool.is_generator || !hit.input.is_empty()) {
        return vec![hit];
    }
    let wanted = query.to_lowercase();
    let is_named = |tool: &&Tool| {
        tool.name.to_lowercase().contains(&wanted) || tool.words.iter().any(|word| word.starts_with(&wanted))
    };
    let named: Vec<&'static Tool> = listed().filter(is_named).collect();
    if !named.is_empty() {
        return named.into_iter().map(|tool| Hit::new(tool, if tool.is_generator { "" } else { clipboard })).collect();
    }
    let useful = listed().filter(|tool| !tool.is_generator).map(|tool| Hit::new(tool, query));
    useful.filter(|hit| hit.result.is_some()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str, clipboard: &str) -> Vec<&'static str> {
        find(query, clipboard).into_iter().map(|hit| hit.tool.name).collect()
    }

    #[test]
    fn runs_a_tool_by_its_word() {
        assert_eq!(direct("base64 hi there").unwrap().result.as_deref(), Some("aGkgdGhlcmU="));
        assert!(direct("uuid").is_some());
        assert!(direct("base64").is_none());
        assert_eq!(direct("timestamp").unwrap().tool.name, "Current Timestamp");
        assert_eq!(direct("timestamp 1700000000").unwrap().tool.name, "Timestamp to Date");
        assert!(direct("chrome").is_none());
    }

    #[test]
    fn offers_what_fits_the_clipboard() {
        assert_eq!(names("", "{\"a\":1}")[4..6], ["Format JSON", "Shorten JSON"]);
        assert!(!names("", "hello").contains(&"Format JSON"));
        assert!(names("", "1700000000").contains(&"Timestamp to Date"));
        assert_eq!(names("", ""), ["UUID", "UUID v7", "Password", "Current Timestamp"]);
    }

    #[test]
    fn searches_by_name_or_uses_the_text() {
        assert_eq!(names("json", "hello"), ["Format JSON", "Shorten JSON"]);
        assert!(find("json", "hello")[0].result.is_none());
        assert_eq!(names("1700000000", "")[0], "Timestamp to Date");
        assert_eq!(names("sha256 hello", "other"), ["SHA-256"]);
    }

    #[test]
    fn leaves_encodings_to_their_own_page() {
        assert_eq!(names("", "aGFsbG8="), ["UUID", "UUID v7", "Password", "Current Timestamp"]);
        assert!(names("md5", "hello").is_empty());
    }
}
