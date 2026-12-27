use std::cmp::Ordering;

use gpui_kit::Keystroke;

use super::keys::{Cap, Stage, Step};
use crate::core::Icon;
use crate::ui::theme::{BLUE, GRAY, GREEN, ORANGE, RED};

pub enum Press {
    Launcher,
    Text(&'static str),
    Key(&'static str),
    Ctrl(&'static str),
}

pub struct View {
    pub chip: &'static str,
    pub empty: &'static str,
    pub text: &'static str,
    pub rows: &'static [(Icon, &'static str, &'static str)],
}

pub struct Lesson {
    pub title: &'static str,
    pub hint: &'static str,
    pub presses: &'static [Press],
    pub before: Option<View>,
    pub after: View,
}

const CALCULATOR: (Icon, &str, &str) = (("calculator", ORANGE), "Calculator", "Application");
const START: View = View { chip: "", empty: "Search for apps and commands...", text: "", rows: &[] };

pub static LESSONS: [Lesson; 6] = [
    Lesson {
        title: "Open WinCast",
        hint: "This works in every app. The same keys close it again.",
        presses: &[Press::Launcher],
        before: None,
        after: START,
    },
    Lesson {
        title: "Type a few letters, then press Enter",
        hint: "Try calc. A few letters are enough for every app and command.",
        presses: &[Press::Text("calc"), Press::Key("enter")],
        before: Some(START),
        after: View { chip: "", empty: "Search for apps and commands...", text: "calc", rows: &[CALCULATOR] },
    },
    Lesson {
        title: "See what else you can do",
        hint: "Ctrl + K shows more for the selected item, like Set Hotkey or Add to Favorites.",
        presses: &[Press::Ctrl("k")],
        before: Some(View { chip: "", empty: "Search for apps and commands...", text: "calc", rows: &[CALCULATOR] }),
        after: View {
            chip: "",
            empty: "",
            text: "calc",
            rows: &[(("star", ORANGE), "Add to Favorites", ""), (("keyboard", GRAY), "Set Hotkey", "")],
        },
    },
    Lesson {
        title: "Search your files with f and Space",
        hint: "In the same way: s for the web, c for the clipboard and e for emoji.",
        presses: &[Press::Key("f"), Press::Key("space")],
        before: Some(START),
        after: View {
            chip: "Files",
            empty: "Search files...",
            text: "",
            rows: &[
                (("file-text", BLUE), "Invoice.pdf", "~/Documents"),
                (("image", GREEN), "Holiday.jpg", "~/Pictures"),
            ],
        },
    },
    Lesson {
        title: "Open the settings",
        hint: "Change the look, set hotkeys and turn off what you don't need.",
        presses: &[Press::Ctrl(",")],
        before: Some(START),
        after: View {
            chip: "Settings",
            empty: "Search settings...",
            text: "",
            rows: &[(("palette", RED), "Theme", "Dark"), (("keyboard", GRAY), "WinCast", "Record Hotkey")],
        },
    },
    Lesson {
        title: "Go back",
        hint: "Esc leaves one step at a time. At the start it closes WinCast.",
        presses: &[Press::Key("escape")],
        before: Some(View { chip: "Settings", empty: "Search settings...", text: "", rows: &[] }),
        after: START,
    },
];

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Progress {
    pub press: usize,
    pub letters: usize,
}

impl Lesson {
    pub fn is_done(&self, progress: Progress) -> bool {
        progress.press >= self.presses.len()
    }

    pub fn typed(&self, progress: Progress) -> &'static str {
        match self.presses.first() {
            Some(Press::Text(text)) if progress.press == 0 => &text[..progress.letters],
            Some(Press::Text(text)) => text,
            _ => "",
        }
    }

    pub fn next(&self, progress: Progress, stroke: &Keystroke) -> Option<Progress> {
        let (key, held) = (stroke.key.as_str(), stroke.modifiers);
        let is_plain = !(held.control || held.alt || held.platform || held.shift);
        let is_ctrl = held.control && !(held.alt || held.platform || held.shift);
        let after = Progress { press: progress.press + 1, letters: 0 };
        match self.presses.get(progress.press)? {
            Press::Launcher => None,
            Press::Key(wanted) => (is_plain && key == *wanted).then_some(after),
            Press::Ctrl(wanted) => (is_ctrl && key == *wanted).then_some(after),
            Press::Text(text) => {
                let letters = progress.letters + 1;
                let is_next = is_plain && text.get(progress.letters..letters) == Some(key);
                let next = if letters == text.len() { after } else { Progress { letters, ..progress } };
                is_next.then_some(next)
            }
        }
    }

    pub fn steps<'a>(&self, progress: Progress, launcher: &'a [String]) -> Vec<Step<'a>> {
        let steps = self.presses.iter().enumerate().map(|(at, press)| {
            let stage = match at.cmp(&progress.press) {
                Ordering::Less => Stage::Done,
                Ordering::Equal => Stage::Now,
                Ordering::Greater => Stage::Later,
            };
            let names: Vec<&str> = match press {
                Press::Launcher => launcher.iter().map(String::as_str).collect(),
                Press::Key(key) => vec![key],
                Press::Ctrl(key) => vec!["ctrl", key],
                Press::Text(text) => text.split("").filter(|letter| !letter.is_empty()).collect(),
            };
            let is_together = !matches!(press, Press::Text(_));
            let caps = names.into_iter().enumerate().map(|(at, name)| {
                let stage = match at.cmp(&progress.letters) {
                    _ if is_together || stage != Stage::Now => stage,
                    Ordering::Less => Stage::Done,
                    Ordering::Equal => Stage::Now,
                    Ordering::Greater => Stage::Later,
                };
                Cap { name, stage }
            });
            Step { caps: caps.collect(), is_together }
        });
        steps.collect()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Keystroke;

    use super::{LESSONS, Progress, Stage};

    fn press(lesson: usize, keys: &[&'static str]) -> Progress {
        keys.iter().fold(Progress::default(), |progress, keys| {
            LESSONS[lesson].next(progress, &Keystroke::parse(keys).unwrap()).unwrap_or(progress)
        })
    }

    #[test]
    fn follows_the_right_keys() {
        assert!(LESSONS[1].is_done(press(1, &["c", "a", "l", "c", "enter"])));
        assert!(LESSONS[2].is_done(press(2, &["ctrl-k"])));
        assert!(LESSONS[3].is_done(press(3, &["f", "space"])));
        assert!(LESSONS[4].is_done(press(4, &["ctrl-,"])));
        assert!(LESSONS[5].is_done(press(5, &["escape"])));
    }

    #[test]
    fn waits_for_the_right_keys() {
        let typed = press(1, &["c", "x", "a"]);
        assert_eq!(LESSONS[1].typed(typed), "ca");
        let steps = LESSONS[1].steps(typed, &[]);
        let stages: Vec<Stage> = steps.iter().flat_map(|step| step.caps.iter().map(|cap| cap.stage)).collect();
        assert_eq!(stages, [Stage::Done, Stage::Done, Stage::Now, Stage::Later, Stage::Later]);
        assert_eq!(press(2, &["k", "ctrl-shift-k", "alt-k"]), Progress::default());
        let launcher = ["alt".to_string(), "space".to_string()];
        let steps = LESSONS[0].steps(Progress::default(), &launcher);
        assert!(steps[0].is_together && steps[0].caps.iter().map(|cap| cap.name).eq(["alt", "space"]));
    }
}
