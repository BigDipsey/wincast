use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone};

const DATE: &str = "%Y-%m-%d";
const MILLISECONDS_FROM: i64 = 100_000_000_000;
const SHORTEST: usize = 9;
const TIMES: [&str; 5] =
    ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M:%S", "%d.%m.%Y %H:%M", "%d.%m.%Y %H:%M:%S"];

pub fn now(text: &str) -> Option<String> {
    text.is_empty().then(|| Local::now().timestamp().to_string())
}

pub fn to_date(text: &str) -> Option<String> {
    let text = text.trim();
    let number: i64 = text.parse().ok().filter(|_| text.len() >= SHORTEST)?;
    let time = match number.abs() < MILLISECONDS_FROM {
        true => DateTime::from_timestamp(number, 0),
        false => DateTime::from_timestamp_millis(number),
    };
    Some(time?.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S %:z").to_string())
}

pub fn to_timestamp(text: &str) -> Option<String> {
    let text = text.trim();
    if let Ok(time) = DateTime::parse_from_rfc3339(text) {
        return Some(time.timestamp().to_string());
    }
    let day = || [DATE, "%d.%m.%Y"].iter().find_map(|format| NaiveDate::parse_from_str(text, format).ok());
    let time = TIMES.iter().find_map(|format| NaiveDateTime::parse_from_str(text, format).ok());
    let time = time.or_else(|| day().map(|day| day.and_time(NaiveTime::MIN)))?;
    Some(Local.from_local_datetime(&time).earliest()?.timestamp().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_both_ways() {
        let date = to_date("1700000000").unwrap();
        assert_eq!(to_date("1700000000000").unwrap(), date);
        assert_eq!(to_timestamp(&date[..19]).as_deref(), Some("1700000000"));
        assert_eq!(to_timestamp("2023-11-14T22:13:20Z").as_deref(), Some("1700000000"));
        assert_eq!(to_timestamp("14.11.2023"), to_timestamp("2023-11-14"));
    }

    #[test]
    fn ignores_other_text() {
        assert_eq!((to_date("3000"), to_date("hello")), (None, None));
        assert_eq!((to_timestamp("tomorrow"), to_timestamp("2023-13-40")), (None, None));
    }
}
