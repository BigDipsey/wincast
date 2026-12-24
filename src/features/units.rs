use crate::core::{AnswerSource, Item, Services};
use crate::features::calculator::{answer, pretty};

pub fn add(services: &Services) {
    services.catalog.borrow_mut().add_answers(UnitConverter);
}

struct UnitConverter;

impl AnswerSource for UnitConverter {
    fn answers(&self, query: &str) -> Vec<Item> {
        convert(query).map(|(question, result)| answer(&question, result)).into_iter().collect()
    }
}

const UNITS: [(&str, &str, f64); 26] = [
    ("m", "length", 1.),
    ("mm", "length", 0.001),
    ("cm", "length", 0.01),
    ("km", "length", 1000.),
    ("in", "length", 0.0254),
    ("ft", "length", 0.3048),
    ("yd", "length", 0.9144),
    ("mi", "length", 1609.344),
    ("g", "weight", 1.),
    ("mg", "weight", 0.001),
    ("kg", "weight", 1000.),
    ("t", "weight", 1_000_000.),
    ("oz", "weight", 28.349523125),
    ("lb", "weight", 453.59237),
    ("s", "time", 1.),
    ("min", "time", 60.),
    ("h", "time", 3600.),
    ("d", "time", 86400.),
    ("l", "volume", 1.),
    ("ml", "volume", 0.001),
    ("dl", "volume", 0.1),
    ("kb", "data", 1e3),
    ("mb", "data", 1e6),
    ("gb", "data", 1e9),
    ("tb", "data", 1e12),
    ("b", "data", 1.),
];

fn convert(input: &str) -> Option<(String, String)> {
    let input = input.trim().to_lowercase();
    let (left, to) = input.split_once(" to ").or_else(|| input.split_once(" in "))?;
    let at = left.find(|c: char| c.is_alphabetic() || c == '°')?;
    let (value, from) = (left[..at].trim().parse::<f64>().ok()?, left[at..].trim());
    let to = to.trim();
    let result = match (from.trim_start_matches('°'), to.trim_start_matches('°')) {
        ("c", "f") => value * 9. / 5. + 32.,
        ("f", "c") => (value - 32.) * 5. / 9.,
        (from, to) => {
            let unit = |name: &str| UNITS.iter().find(|unit| unit.0 == name);
            let (from, to) = (unit(from)?, unit(to)?);
            if from.1 != to.1 {
                return None;
            }
            value * from.2 / to.2
        }
    };
    Some((format!("{} {from}", pretty(value)), format!("{} {to}", pretty(result))))
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn converts() {
        assert_eq!(convert("500 km to mi").unwrap().1, "310.68559612 mi");
        assert_eq!(convert("20 c in f").unwrap().1, "68 f");
    }

    #[test]
    fn ignores_what_does_not_fit() {
        assert_eq!(convert("5 kg to km"), None);
        assert_eq!(convert("how to code"), None);
    }
}
