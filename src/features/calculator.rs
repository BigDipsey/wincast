use gpui_kit::{ClipboardItem, Context, Window};

use crate::core::{AnswerSource, Features, Item, ItemHandler, Kind, Launcher, Services, Setting};
use crate::ui::theme::ORANGE;

const SETTING: &str = "Calculator";
const LONGEST_SUM: usize = 200;

pub fn add(features: &mut Features, services: &Services) {
    services.catalog.borrow_mut().add_answers(Calculator);
    services.setting_list.borrow_mut().add(
        Setting::switch("Calculator", SETTING, ("calculator", ORANGE)).main().explain("Try 128 * 7 or 5 km to mi"),
    );
    features.handler(Kind::Calc, AnswerHandler);
}

pub fn answer(question: &str, answer: String) -> Item {
    Item { description: answer, setting: Some(SETTING), is_card: true, ..Item::new(Kind::Calc, question, "") }
}

struct Calculator;

impl AnswerSource for Calculator {
    fn answers(&self, query: &str) -> Vec<Item> {
        eval(query).map(|value| answer(query.trim(), pretty(value))).into_iter().collect()
    }
}

struct AnswerHandler;

impl ItemHandler for AnswerHandler {
    fn primary(&self) -> &'static str {
        "Copy Answer"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        cx.write_to_clipboard(ClipboardItem::new_string(item.description.clone()));
        launcher.hide(window);
    }
}

fn eval(input: &str) -> Option<f64> {
    let input = input.to_lowercase().replace("mod", "%");
    let chars: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.len() > LONGEST_SUM || !chars.iter().skip(1).any(|c| "+-*/%".contains(*c)) {
        return None;
    }
    let mut at = 0;
    let value = sum(&chars, &mut at)?;
    (at == chars.len() && value.is_finite()).then_some(value)
}

fn sum(c: &[char], at: &mut usize) -> Option<f64> {
    let mut value = product(c, at)?;
    while let Some(&op @ ('+' | '-')) = c.get(*at) {
        *at += 1;
        let next = product(c, at)?;
        value = if op == '+' { value + next } else { value - next };
    }
    Some(value)
}

fn product(c: &[char], at: &mut usize) -> Option<f64> {
    let mut value = number(c, at)?;
    while let Some(&op @ ('*' | '/' | '%')) = c.get(*at) {
        *at += 1;
        let next = number(c, at)?;
        value = match op {
            '*' => value * next,
            '/' => value / next,
            _ => value % next,
        };
    }
    Some(value)
}

fn number(c: &[char], at: &mut usize) -> Option<f64> {
    match c.get(*at)? {
        '-' => {
            *at += 1;
            Some(-number(c, at)?)
        }
        '(' => {
            *at += 1;
            let value = sum(c, at)?;
            (c.get(*at) == Some(&')')).then(|| *at += 1)?;
            Some(value)
        }
        _ => {
            let start = *at;
            while c.get(*at).is_some_and(|d| d.is_ascii_digit() || *d == '.') {
                *at += 1;
            }
            c[start..*at].iter().collect::<String>().parse().ok()
        }
    }
}

pub fn pretty(value: f64) -> String {
    let rounded = (value * 1e8).round() / 1e8;
    if rounded == 0. && value != 0. { format!("{value}") } else { format!("{rounded}") }
}

#[cfg(test)]
mod tests {
    use super::{eval, pretty};

    #[test]
    fn calculates() {
        assert_eq!(eval("2+3*4"), Some(14.0));
        assert_eq!(eval("(2 + 3) * 4"), Some(20.0));
        assert_eq!(eval("-5+2"), Some(-3.0));
    }

    #[test]
    fn finds_the_rest_of_a_division() {
        assert_eq!(eval("17 % 5"), Some(2.0));
        assert_eq!(eval("17 mod 5 + 1"), Some(3.0));
        assert_eq!(eval("17 % 0"), None);
        assert_eq!(eval("20%"), None);
        assert_eq!(eval("model"), None);
    }

    #[test]
    fn ignores_text_and_impossible_sums() {
        assert_eq!(eval("chrome"), None);
        assert_eq!(eval("42"), None);
        assert_eq!(eval("1/0"), None);
    }

    #[test]
    fn hides_rounding_errors() {
        assert_eq!(pretty(0.1 + 0.2), "0.3");
    }
}
