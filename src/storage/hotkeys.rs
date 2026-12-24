use crate::storage::files;

const FILE: &str = "hotkeys.txt";
const HEADER: &str = "# Set these in WinCast (Ctrl+,). One per line: keys = app name\n";

pub fn load_hotkeys() -> Vec<(String, String)> {
    parse(&files::read(FILE).unwrap_or_default())
}

pub fn save_hotkeys(list: &[(String, String)]) {
    let lines: String = list.iter().map(|(keys, app)| format!("{keys} = {app}\n")).collect();
    files::write(FILE, &format!("{HEADER}{lines}"));
}

fn parse(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .filter_map(|line| line.rsplit_once(" = "))
        .map(|(keys, app)| (keys.trim().to_string(), app.trim().to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_keys_and_names() {
        let list = parse("# comment\nalt+shift+c = Google Chrome\nctrl+= = Calculator\nnonsense\n");
        let expected = [("alt+shift+c", "Google Chrome"), ("ctrl+=", "Calculator")];
        assert_eq!(list, expected.map(|(keys, app)| (keys.to_string(), app.to_string())));
    }
}
