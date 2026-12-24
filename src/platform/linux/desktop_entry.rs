use std::path::Path;

#[derive(Default, Debug, PartialEq)]
pub struct DesktopEntry {
    pub name: String,
    pub command: String,
    pub icon: String,
    pub window_class: String,
    pub folder: String,
    pub needs_terminal: bool,
    pub is_hidden: bool,
    pub is_app: bool,
}

impl DesktopEntry {
    pub fn read(path: &Path) -> Option<Self> {
        Some(Self::parse(&std::fs::read_to_string(path).ok()?, &languages()))
    }

    pub fn is_visible(&self) -> bool {
        self.is_app && !self.is_hidden && !self.name.is_empty() && !self.command.is_empty()
    }

    pub fn arguments(&self) -> Vec<String> {
        split(&self.command)
            .into_iter()
            .filter(|word| !is_placeholder(word))
            .map(|word| word.replace("%%", "%"))
            .collect()
    }

    fn parse(text: &str, languages: &[String]) -> Self {
        let mut entry = DesktopEntry::default();
        let mut best_name = usize::MAX;
        let lines = text.lines().skip_while(|line| line.trim() != "[Desktop Entry]").skip(1);
        for line in lines.take_while(|line| !line.starts_with('[')) {
            let Some((key, value)) = line.split_once('=') else { continue };
            let value = value.trim().to_string();
            match key.trim() {
                "Exec" => entry.command = value,
                "Icon" => entry.icon = value,
                "Path" => entry.folder = value,
                "StartupWMClass" => entry.window_class = value,
                "Type" => entry.is_app = value == "Application",
                "Terminal" => entry.needs_terminal = value == "true",
                "NoDisplay" | "Hidden" => entry.is_hidden |= value == "true",
                key => {
                    let rank = name_rank(key, languages);
                    if rank < best_name {
                        (best_name, entry.name) = (rank, value);
                    }
                }
            }
        }
        entry
    }
}

fn name_rank(key: &str, languages: &[String]) -> usize {
    if key == "Name" {
        return languages.len();
    }
    let language = key.strip_prefix("Name[").and_then(|rest| rest.strip_suffix(']'));
    language.and_then(|language| languages.iter().position(|wanted| wanted == language)).unwrap_or(usize::MAX)
}

fn languages() -> Vec<String> {
    let chosen = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().filter_map(|name| std::env::var(name).ok());
    let Some(full) = chosen.into_iter().find(|value| !value.is_empty()) else { return Vec::new() };
    let full = full.split(['.', '@']).next().unwrap_or_default().to_string();
    let short = full.split('_').next().unwrap_or_default().to_string();
    vec![full, short]
}

fn is_placeholder(word: &str) -> bool {
    word.len() == 2 && word.starts_with('%') && word != "%%"
}

fn split(command: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut is_quoted = false;
    let mut letters = command.chars();
    while let Some(letter) = letters.next() {
        match letter {
            '"' => {
                is_quoted = !is_quoted;
                word.get_or_insert_default();
            }
            '\\' => word.get_or_insert_default().extend(letters.next()),
            ' ' if !is_quoted => words.extend(word.take()),
            letter => word.get_or_insert_default().push(letter),
        }
    }
    words.extend(word);
    words
}

#[cfg(test)]
mod tests {
    use super::DesktopEntry;

    const FILES: &str = "[Desktop Entry]\nType=Application\nName=Files\nName[de]=Dateien\nName[de_CH]=Ordner\n\
        Exec=\"/opt/my files/run\" --new %U\nIcon=files\n\n[Desktop Action new]\nName=New Window\nExec=other\n";

    fn parse(languages: &[&str]) -> DesktopEntry {
        DesktopEntry::parse(FILES, &languages.iter().map(|language| language.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn prefers_the_own_language() {
        assert_eq!(parse(&["de_CH", "de"]).name, "Ordner");
        assert_eq!(parse(&["de_AT", "de"]).name, "Dateien");
        assert_eq!(parse(&["fr_CH", "fr"]).name, "Files");
    }

    #[test]
    fn splits_the_command() {
        assert_eq!(parse(&[]).arguments(), ["/opt/my files/run", "--new"]);
        assert!(parse(&[]).is_visible());
    }

    #[test]
    fn hides_what_is_not_an_app() {
        let hidden = DesktopEntry::parse("[Desktop Entry]\nType=Application\nName=A\nExec=a\nNoDisplay=true\n", &[]);
        assert!(!hidden.is_visible());
    }
}
