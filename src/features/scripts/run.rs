use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{Context, Window};

use super::output::Output;
use super::script::Script;
use crate::core::{Launcher, Shared, shared};
use crate::platform::{ScriptNews, announce, start_script, stop_script};

const MOST_LINES: usize = 1000;
const WAITING_LINES: usize = 500;
const PAUSE: Duration = Duration::from_millis(80);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Running,
    Done,
    Failed(Option<i32>),
    Stopped,
}

pub struct Run {
    pub script: Script,
    pub lines: VecDeque<String>,
    pub state: State,
    number: u32,
}

impl Run {
    fn hear(&mut self, news: ScriptNews) {
        match news {
            ScriptNews::Line(line) => {
                if self.lines.len() == MOST_LINES {
                    self.lines.pop_front();
                }
                self.lines.push_back(line);
            }
            ScriptNews::End(_) if self.state == State::Stopped => {}
            ScriptNews::End(Some(0)) => self.state = State::Done,
            ScriptNews::End(code) => self.state = State::Failed(code),
        }
    }

    pub fn stop(&mut self) {
        if self.state == State::Running {
            self.state = State::Stopped;
            stop_script(self.number);
        }
    }

    pub fn text(&self) -> String {
        self.lines.iter().map(String::as_str).collect::<Vec<_>>().join("\n")
    }

    fn result(&self) -> String {
        let last = self.lines.iter().rev().find(|line| !line.trim().is_empty()).cloned();
        match self.state {
            State::Failed(_) => format!("Failed: {}", last.unwrap_or_else(|| "no output".to_string())),
            _ => last.unwrap_or_else(|| "Done".to_string()),
        }
    }
}

#[derive(Clone)]
pub struct Runs(Shared<HashMap<PathBuf, Shared<Run>>>);

impl Runs {
    pub fn new() -> Self {
        Runs(shared(HashMap::new()))
    }

    fn running(&self, path: &Path) -> Option<Shared<Run>> {
        self.0.borrow().get(path).filter(|run| run.borrow().state == State::Running).cloned()
    }

    pub fn is_running(&self, path: &Path) -> bool {
        self.running(path).is_some()
    }

    pub fn stop_all(&self) {
        self.0.borrow().values().for_each(|run| run.borrow_mut().stop());
    }

    pub fn open(
        &self,
        script: &Script,
        input: &str,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) {
        if let Some(run) = self.running(&script.path) {
            return launcher.show_screen(Rc::new(Output::new(run)), cx);
        }
        let (sender, news) = async_channel::bounded(WAITING_LINES);
        let home = std::env::home_dir().unwrap_or_else(std::env::temp_dir);
        let folder = script.folder.clone().unwrap_or(home);
        let number = match start_script(&script.path, input, &folder, sender) {
            Ok(number) => number,
            Err(error) => return launcher.say(error, cx),
        };
        let run = Run { script: script.clone(), lines: VecDeque::new(), state: State::Running, number };
        let run = shared(run);
        self.0.borrow_mut().insert(script.path.clone(), run.clone());
        if script.is_silent {
            launcher.hide(window);
        } else {
            launcher.show_screen(Rc::new(Output::new(run.clone())), cx);
        }
        cx.spawn(async move |launcher, cx| {
            while let Ok(first) = news.recv().await {
                run.borrow_mut().hear(first);
                while let Ok(next) = news.try_recv() {
                    run.borrow_mut().hear(next);
                }
                if launcher.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
                cx.background_executor().timer(PAUSE).await;
            }
            let is_hidden = cx.update(|cx| cx.active_window().is_none());
            let (name, result, was_stopped) = {
                let run = run.borrow();
                (run.script.name.clone(), run.result(), run.state == State::Stopped)
            };
            if is_hidden && !was_stopped {
                cx.background_executor().spawn(async move { announce(&name, &result) }).await;
            }
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run() -> Run {
        Run { script: Script::default(), lines: VecDeque::new(), state: State::Running, number: 0 }
    }

    #[test]
    fn keeps_the_newest_lines() {
        let mut run = run();
        (0..MOST_LINES + 5).for_each(|line| run.hear(ScriptNews::Line(line.to_string())));
        assert_eq!((run.lines.len(), run.lines[0].as_str()), (MOST_LINES, "5"));
    }

    #[test]
    fn tells_how_it_ended() {
        let end = |code| {
            let mut run = run();
            run.hear(ScriptNews::Line("last".into()));
            run.hear(ScriptNews::Line(" ".into()));
            run.hear(ScriptNews::End(code));
            (run.state, run.result())
        };
        assert_eq!(end(Some(0)), (State::Done, "last".into()));
        assert_eq!(end(Some(2)), (State::Failed(Some(2)), "Failed: last".into()));
    }
}
