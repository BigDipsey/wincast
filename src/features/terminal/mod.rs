mod completion;
mod console;
mod page;
mod place;
mod shells;

use crate::core::{AnswerSource, Command, EXTRAS, Features, Item, Kind, Services, Setting};
use crate::storage::{ShellCommand, completions_file};
use crate::ui::theme::GREEN;
use console::{Console, remove_old_files};
use page::{RunHandler, RunPage, row};
use shells::{ShellHandler, ShellPage};

const SETTING: &str = "Run commands";
const HELP: &str = "Type > and a command to run it in a terminal. Tab completes it, Shift+Tab changes the shell.";
const ICON: (&str, u32) = ("square-terminal", GREEN);

pub fn add(features: &mut Features, services: &Services) {
    let console = Console::load();
    if console.shells.is_empty() {
        return;
    }
    let words = "terminal shell cmd powershell bash console konsole befehl ausführen";
    let command = Command::page("Run Command", ICON, words, page::NAME);
    services.commands.borrow_mut().add(command.setting(SETTING));
    let words = "autocomplete vervollständigung vorschläge own commands";
    let edit = Command::new("Edit Command Suggestions", ("list-plus", GREEN), words, |_, launcher, window, cx| {
        launcher.open_target(&completions_file(), window, cx);
    });
    services.commands.borrow_mut().add(edit.setting(SETTING).not_suggested());
    services.setting_list.borrow_mut().add(Setting::switch(EXTRAS, SETTING, ICON).off().explain(HELP));
    services.catalog.borrow_mut().add_answers(ShellAnswers(console.clone()));
    features.page(RunPage::new(console.clone()));
    features.page(ShellPage(console.clone()));
    features.handler(Kind::ShellCommand, RunHandler(console.clone()));
    features.handler(Kind::Shell, ShellHandler(console.clone()));
    features.on_open(move |_, _| console.reload_lists());
    features.on_start(|_, cx| cx.background_executor().spawn(async { remove_old_files() }).detach());
}

struct ShellAnswers(Console);

impl AnswerSource for ShellAnswers {
    fn answers(&self, query: &str) -> Vec<Item> {
        let Some((word, command)) = query.split_once(' ') else { return Vec::new() };
        let shell = self.0.shells.iter().find(|shell| shell.keywords.first() == Some(&word));
        let shell = shell.or_else(|| self.0.shells.iter().find(|shell| shell.keywords.contains(&word)));
        let Some(shell) = shell.filter(|_| !command.trim().is_empty()) else { return Vec::new() };
        let command = ShellCommand { shell: shell.name.to_string(), ..self.0.command(command.trim()) };
        vec![Item { setting: Some(SETTING), ..row(&command, "Run Command") }]
    }
}
