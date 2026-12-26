use chrono::{DateTime, Local, NaiveTime, TimeDelta};

const LONGEST: i64 = 7 * 24 * 3600;
const UNITS: [(&[&str], i64); 3] = [
    (&["s", "sec", "secs", "second", "seconds", "sek", "sekunde", "sekunden"], 1),
    (&["m", "min", "mins", "minute", "minutes", "minuten"], 60),
    (&["h", "hr", "hrs", "hour", "hours", "std", "stunde", "stunden"], 3600),
];

#[derive(PartialEq, Debug)]
pub struct Wish {
    pub seconds: i64,
    pub name: String,
}

impl Wish {
    pub fn read(text: &str, now: DateTime<Local>) -> Option<Self> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let (seconds, rest) = until_clock(&words, now).or_else(|| length(&words))?;
        (1..=LONGEST).contains(&seconds).then(|| Wish { seconds, name: rest.join(" ") })
    }
}

fn until_clock<'a>(words: &[&'a str], now: DateTime<Local>) -> Option<(i64, Vec<&'a str>)> {
    let (first, rest) = words.split_first()?;
    let clock = NaiveTime::parse_from_str(first, "%H:%M").ok()?;
    let today = now.with_time(clock).earliest()?;
    let end = if today > now { today } else { (now + TimeDelta::days(1)).with_time(clock).earliest()? };
    Some(((end - now).num_seconds(), rest.to_vec()))
}

fn length<'a>(words: &[&'a str]) -> Option<(i64, Vec<&'a str>)> {
    let (mut seconds, mut at) = (0, 0);
    while let Some((more, used)) = part(&words[at..], at == 0) {
        seconds += more;
        at += used;
    }
    (at > 0).then(|| (seconds, words[at..].to_vec()))
}

fn part(words: &[&str], is_first: bool) -> Option<(i64, usize)> {
    let word = words.first()?.to_lowercase();
    if let Ok(number) = word.replace(',', ".").parse::<f64>() {
        let unit = words.get(1).and_then(|next| unit(&next.to_lowercase()));
        return match unit {
            Some(unit) => Some((times(number, unit), 2)),
            None => is_first.then(|| (times(number, 60), 1)),
        };
    }
    let (mut seconds, mut rest) = (0, word.as_str());
    while !rest.is_empty() {
        let end = rest.find(|letter: char| letter.is_alphabetic())?;
        let next = rest[end..].find(|letter: char| !letter.is_alphabetic()).map_or(rest.len(), |next| end + next);
        seconds += times(rest[..end].replace(',', ".").parse().ok()?, unit(&rest[end..next])?);
        rest = &rest[next..];
    }
    Some((seconds, 1))
}

fn unit(name: &str) -> Option<i64> {
    UNITS.iter().find(|(names, _)| names.contains(&name)).map(|(_, seconds)| *seconds)
}

fn times(number: f64, unit: i64) -> i64 {
    (number * unit as f64).round() as i64
}

pub fn pretty_length(seconds: i64) -> String {
    let parts = [(seconds / 3600, "h"), (seconds / 60 % 60, "min"), (seconds % 60, "s")];
    let parts = parts.iter().filter(|(number, _)| *number > 0).map(|(number, unit)| format!("{number} {unit}"));
    parts.collect::<Vec<_>>().join(" ")
}

pub fn countdown(seconds: i64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 { format!("{hours}:{minutes:02}:{seconds:02}") } else { format!("{minutes}:{seconds:02}") }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    fn read(text: &str) -> Option<(i64, String)> {
        let now = Local.with_ymd_and_hms(2026, 6, 10, 15, 0, 0).unwrap();
        Wish::read(text, now).map(|wish| (wish.seconds, wish.name))
    }

    #[test]
    fn reads_lengths() {
        assert_eq!(read("10m pizza"), Some((600, "pizza".into())));
        assert_eq!(read("1h30m"), Some((5400, String::new())));
        assert_eq!(read("1 h 30 min big cake"), Some((5400, "big cake".into())));
        assert_eq!(read("1,5 stunden"), Some((5400, String::new())));
        assert_eq!(read("5 eggs"), Some((300, "eggs".into())));
        assert_eq!(read("90s 7 samurai"), Some((90, "7 samurai".into())));
    }

    #[test]
    fn reads_times_of_the_day() {
        assert_eq!(read("15:30 call"), Some((1800, "call".into())));
        assert_eq!(read("14:00"), Some((23 * 3600, String::new())));
    }

    #[test]
    fn ignores_everything_else() {
        for text in ["", "pizza", "0", "-5", "10x", "900h", "25:00", "nan", "inf"] {
            assert_eq!(read(text), None, "{text}");
        }
    }

    #[test]
    fn writes_lengths() {
        assert_eq!(pretty_length(5405), "1 h 30 min 5 s");
        assert_eq!((countdown(65), countdown(3661)), ("1:05".into(), "1:01:01".into()));
    }
}
