use crate::core::Item;
use crate::storage::Usage;

const MOST_RESULTS: usize = 30;

pub struct Ranking<'a> {
    query: String,
    usage: &'a Usage,
    hits: Vec<(i32, Item)>,
    lowest: i32,
}

impl<'a> Ranking<'a> {
    pub fn new(query: &str, usage: &'a Usage) -> Self {
        Ranking { query: query.trim().to_lowercase(), usage, hits: Vec::new(), lowest: i32::MIN }
    }

    pub fn offer(&mut self, item: &Item, bonus: i32) {
        if self.query.is_empty() {
            return;
        }
        let by_word = (self.query.len() > 2 && item.words.contains(&self.query)).then_some(300);
        let Some(score) = fuzzy(&item.key, &self.query).max(by_word) else { return };
        let score = score + bonus + self.usage.count(&item.path).min(20) as i32 * 25;
        if score < self.lowest {
            return;
        }
        self.hits.push((score, item.clone()));
        if self.hits.len() > MOST_RESULTS * 20 {
            self.keep_best();
        }
    }

    pub fn finish(mut self) -> Vec<Item> {
        self.keep_best();
        let mut best: Vec<Item> = self.hits.into_iter().map(|(_, item)| item).collect();
        let mut order: Vec<&str> = Vec::new();
        for item in &best {
            if !order.contains(&item.section) {
                order.push(item.section);
            }
        }
        best.sort_by_key(|item| order.iter().position(|section| *section == item.section));
        best
    }

    fn keep_best(&mut self) {
        self.hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.key.cmp(&b.1.key)));
        self.hits.truncate(MOST_RESULTS);
        if let Some((score, _)) = self.hits.get(MOST_RESULTS - 1) {
            self.lowest = *score;
        }
    }
}

pub fn fuzzy(name: &str, query: &str) -> Option<i32> {
    let length = name.chars().count() as i32;
    if name == query {
        return Some(1000);
    }
    if name.starts_with(query) {
        return Some(800 - length);
    }
    if name.contains(query) {
        return Some(500 - length);
    }
    let mut wanted = query.chars().filter(|c| *c != ' ').peekable();
    let mut score = 100;
    let mut previous = ' ';
    for c in name.chars() {
        if wanted.peek() == Some(&c) {
            wanted.next();
            score += if matches!(previous, ' ' | '-' | '_') { 30 } else { 1 };
        }
        previous = c;
    }
    (wanted.peek().is_none() && score >= 130).then_some(score - length)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Kind;

    #[test]
    fn finds_names_by_their_letters() {
        assert!(fuzzy("visual studio code", "vsc").is_some());
        assert!(fuzzy("google chrome", "chrome").is_some());
        assert!(fuzzy("notepad", "xyz").is_none());
        assert!(fuzzy("chrome", "chr") > fuzzy("google chrome", "chr"));
    }

    #[test]
    fn finds_items_by_other_words() {
        let usage = Usage::default();
        let mut ranking = Ranking::new("beend", &usage);
        ranking.offer(&Item::builtin(Kind::Command, "Quit WinCast", ("x", 0), "beenden exit"), 0);
        assert_eq!(ranking.finish().len(), 1);
    }

    #[test]
    fn keeps_only_the_best() {
        let usage = Usage::default();
        let mut ranking = Ranking::new("item", &usage);
        for number in 0..5000 {
            ranking.offer(&Item::new(Kind::Command, format!("item {number}"), ""), 0);
        }
        ranking.offer(&Item::new(Kind::Command, "item", ""), 0);
        let best = ranking.finish();
        assert_eq!((best.len(), best[0].name.as_str()), (MOST_RESULTS, "item"));
    }
}
