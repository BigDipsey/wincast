use serde::de::IgnoredAny;

const INDENT: &str = "  ";

pub fn format(text: &str) -> Option<String> {
    let mut pretty = String::new();
    let mut depth = 0;
    let mut parts = parts(text)?.into_iter().peekable();
    let new_line = |pretty: &mut String, depth: usize| {
        pretty.push('\n');
        pretty.push_str(&INDENT.repeat(depth));
    };
    while let Some(part) = parts.next() {
        match part {
            "{" | "[" => {
                pretty.push_str(part);
                if parts.peek().is_some_and(|next| matches!(*next, "}" | "]")) {
                    pretty.push_str(parts.next()?);
                } else {
                    depth += 1;
                    new_line(&mut pretty, depth);
                }
            }
            "}" | "]" => {
                depth -= 1;
                new_line(&mut pretty, depth);
                pretty.push_str(part);
            }
            "," => {
                pretty.push(',');
                new_line(&mut pretty, depth);
            }
            ":" => pretty.push_str(": "),
            value => pretty.push_str(value),
        }
    }
    Some(pretty)
}

pub fn shorten(text: &str) -> Option<String> {
    parts(text).map(|parts| parts.concat())
}

fn parts(text: &str) -> Option<Vec<&str>> {
    let text = text.trim();
    if !text.starts_with(['{', '[']) || serde_json::from_str::<IgnoredAny>(text).is_err() {
        return None;
    }
    let mut parts = Vec::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let end = match first {
            '"' => end_of_text(rest),
            '{' | '}' | '[' | ']' | ',' | ':' => 1,
            _ => rest.find(|letter: char| "{}[],:".contains(letter) || letter.is_whitespace()).unwrap_or(rest.len()),
        };
        parts.push(&rest[..end]);
        rest = rest[end..].trim_start();
    }
    Some(parts)
}

fn end_of_text(text: &str) -> usize {
    let mut is_escaped = false;
    let end = text.char_indices().skip(1).find(|(_, letter)| {
        let is_end = *letter == '"' && !is_escaped;
        is_escaped = *letter == '\\' && !is_escaped;
        is_end
    });
    end.map_or(text.len(), |(at, _)| at + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_without_changing_values() {
        let text = r#" {"z":12345678901234567890123,"a":[1.0,{}, []],"t":"a \" { , é"} "#;
        let pretty = "{\n  \"z\": 12345678901234567890123,\n  \"a\": [\n    1.0,\n    {},\n    []\n  ],\n  \"t\": \"a \\\" { , é\"\n}";
        assert_eq!(format(text).unwrap(), pretty);
        assert_eq!(shorten(pretty).unwrap(), r#"{"z":12345678901234567890123,"a":[1.0,{},[]],"t":"a \" { , é"}"#);
    }

    #[test]
    fn ignores_text_that_is_not_json() {
        for text in ["", "hello", "{a: 1}", "[1,", "42", "{\"a\" 1}"] {
            assert_eq!(format(text), None, "{text}");
        }
    }
}
