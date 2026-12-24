use std::error::Error;
use std::io::{BufRead, BufReader};
use std::sync::mpsc::{Receiver, Sender, channel};

use serde_json::{Value, json};

use super::{Assistant, Piece, Turn};

const ADDRESS: &str = "https://api.anthropic.com/v1/messages";
const VERSION: &str = "2023-06-01";
const KEY: &str = "ANTHROPIC_API_KEY";
const LONGEST_ANSWER: u32 = 1024;
const MODELS: [&str; 3] = ["Haiku", "Sonnet", "Opus"];

pub struct Claude;

impl Assistant for Claude {
    fn models(&self) -> &'static [&'static str] {
        &MODELS
    }

    fn ask(&self, turns: &[Turn], model: &str) -> Receiver<Piece> {
        let (messages, model) = (messages(turns), model_id(model));
        let (sender, receiver) = channel();
        std::thread::spawn(move || {
            if let Err(error) = stream(messages, model, &sender) {
                let _ = sender.send(Piece::Error(error.to_string()));
            }
        });
        receiver
    }
}

fn model_id(name: &str) -> &'static str {
    match name {
        "Sonnet" => "claude-sonnet-5-6",
        "Opus" => "claude-opus-5-6",
        _ => "claude-haiku-5-5",
    }
}

fn messages(turns: &[Turn]) -> Vec<Value> {
    let Some((last, old)) = turns.split_last() else { return Vec::new() };
    let answered = old.iter().filter(|turn| !turn.has_failed && !turn.answer.is_empty());
    let mut messages: Vec<Value> = answered
        .flat_map(|turn| {
            let question = json!({ "role": "user", "content": turn.question });
            [question, json!({ "role": "assistant", "content": turn.answer })]
        })
        .collect();
    messages.push(json!({ "role": "user", "content": last.question }));
    messages
}

fn stream(messages: Vec<Value>, model: &str, sender: &Sender<Piece>) -> Result<(), Box<dyn Error>> {
    let key = std::env::var(KEY).map_err(|_| format!("{KEY} is not set"))?;
    let request = ureq::post(ADDRESS).header("x-api-key", &key).header("anthropic-version", VERSION);
    let body = json!({ "model": model, "max_tokens": LONGEST_ANSWER, "stream": true, "messages": messages });
    let mut response = request.send_json(body)?;
    for line in BufReader::new(response.body_mut().as_reader()).lines() {
        let line = line?;
        let Some(data) = line.strip_prefix("data: ") else { continue };
        let event: Value = serde_json::from_str(data)?;
        let Some(text) = event["delta"]["text"].as_str() else { continue };
        if sender.send(Piece::Text(text.to_string())).is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_failed_questions() {
        let turn = |question: &str, answer: &str, has_failed| Turn {
            question: question.into(),
            answer: answer.into(),
            has_failed,
        };
        let turns = [turn("a", "b", false), turn("c", "broken", true), turn("d", "", false)];
        let texts: Vec<Value> = messages(&turns).into_iter().map(|message| message["content"].clone()).collect();
        assert_eq!(texts, ["a", "b", "d"]);
    }
}
