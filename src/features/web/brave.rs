use std::error::Error;

use gpui_kit::{App, Task};

use super::{SearchEngine, WebResult};
use crate::platform::user_variable;

const ADDRESS: &str = "https://api.search.brave.com/res/v1/web/search";
const KEY: &str = "BRAVE_API_KEY";

pub struct Brave;

impl SearchEngine for Brave {
    fn help(&self) -> &'static str {
        "https://brave.com/search/api/"
    }

    fn start(&self, words: String, cx: &App) -> Task<Result<Vec<WebResult>, String>> {
        cx.background_executor().spawn(async move { fetch(&words).map_err(|error| error.to_string()) })
    }
}

fn fetch(words: &str) -> Result<Vec<WebResult>, Box<dyn Error>> {
    let key = user_variable(KEY).ok_or_else(|| format!("{KEY} is not set"))?;
    let request = ureq::get(ADDRESS).query("q", words).query("count", "8").header("X-Subscription-Token", &key);
    let json: serde_json::Value = request.call()?.body_mut().read_json()?;
    let results = json["web"]["results"].as_array().cloned().unwrap_or_default();
    Ok(results.iter().map(read).collect())
}

fn read(result: &serde_json::Value) -> WebResult {
    let text = |field: &str| result[field].as_str().unwrap_or("").to_string();
    let description = text("description").replace("<strong>", "").replace("</strong>", "");
    WebResult { title: text("title"), url: text("url"), description }
}
