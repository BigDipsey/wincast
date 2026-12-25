use std::error::Error;

use gpui_kit::{App, Task};
use serde_json::Value;

use super::SuggestionSource;

const ADDRESS: &str = "https://duckduckgo.com/ac/";

pub struct DuckDuckGo;

impl SuggestionSource for DuckDuckGo {
    fn start(&self, words: String, cx: &App) -> Task<Vec<String>> {
        cx.background_executor().spawn(async move {
            fetch(&words).unwrap_or_else(|error| {
                eprintln!("no search suggestions: {error}");
                Vec::new()
            })
        })
    }
}

fn fetch(words: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let request = ureq::get(ADDRESS).query("q", words).query("type", "list");
    Ok(read(&request.call()?.body_mut().read_json()?))
}

fn read(answer: &Value) -> Vec<String> {
    let suggestions = answer[1].as_array().into_iter().flatten();
    suggestions.filter_map(|text| text.as_str().map(str::to_string)).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn reads_the_suggestions() {
        assert_eq!(super::read(&json!(["owl", ["owl", "owl carousel"]])), ["owl", "owl carousel"]);
        assert!(super::read(&json!({ "error": "busy" })).is_empty());
    }
}
