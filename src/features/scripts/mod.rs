mod input;
mod output;
mod run;
mod script;

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::{Context, Window};

use crate::core::{
    Action, Command, Features, Item, ItemHandler, ItemSource, Kind, Launcher, Question, Services, Setting, Shared,
    shared,
};
use crate::ui::theme::BLUE;
use input::{InputHandler, InputPage};
use run::Runs;
use script::{Script, all, folder};

const SETTING: &str = "Scripts";
const HELP: &str = "Every script in the scripts folder becomes a command. Create Script makes the first one for you.";
const TEMPLATE: &str = include_str!("template.txt");
const START: &str = if cfg!(windows) { "" } else { "#!/bin/sh\n" };
const ENDING: &str = if cfg!(windows) { "ps1" } else { "sh" };
const GREETING: &str =
    if cfg!(windows) { "Write-Output \"Hello from WinCast\"\n" } else { "echo \"Hello from WinCast\"\n" };

type Scripts = Shared<Vec<Script>>;

pub fn add(features: &mut Features, services: &Services) {
    let (scripts, chosen, runs) = (shared(all()), shared(None), Runs::new());
    let mut commands = services.commands.borrow_mut();
    let create = Command::new(
        "Create Script",
        ("file-plus", BLUE),
        "new neu skript powershell bash",
        |_, launcher, window, cx| {
            let result = create();
            match result {
                Ok(path) => launcher.open_target(&path, window, cx),
                Err(error) => launcher.say(error, cx),
            }
        },
    );
    let show =
        Command::new("Open Scripts Folder", ("folder-open", BLUE), "skripte ordner", |_, launcher, window, cx| {
            launcher.open_target(&folder(), window, cx);
        });
    commands.add(create.setting(SETTING).not_suggested());
    commands.add(show.setting(SETTING).not_suggested());
    let setting = Setting::switch("Launcher", SETTING, ("square-terminal", BLUE)).explain(HELP);
    services.setting_list.borrow_mut().add(setting);

    services.catalog.borrow_mut().add(ScriptSource { scripts: scripts.clone(), runs: runs.clone() });
    features.page(InputPage(chosen.clone()));
    features.handler(Kind::ScriptInput, InputHandler { script: chosen.clone(), runs: runs.clone() });
    features.handler(Kind::Script, ScriptHandler { scripts: scripts.clone(), chosen, runs: runs.clone() });
    features.on_open(move |_, _| *scripts.borrow_mut() = all());
    features.on_start(move |_, cx| {
        cx.on_app_quit(move |_, _| {
            runs.stop_all();
            async {}
        })
        .detach();
    });
}

fn create() -> Result<PathBuf, String> {
    let names = std::iter::once("my-script".to_string()).chain((2..).map(|number| format!("my-script-{number}")));
    let paths = names.map(|name| folder().join(format!("{name}.{ENDING}")));
    let path = paths.into_iter().find(|path| !path.exists()).ok_or("The scripts folder is full")?;
    std::fs::write(&path, format!("{START}{TEMPLATE}{GREETING}")).map_err(|error| error.to_string())?;
    Ok(path)
}

struct ScriptSource {
    scripts: Scripts,
    runs: Runs,
}

impl ItemSource for ScriptSource {
    fn visit(&self, visit: &mut dyn FnMut(&Item)) {
        for script in self.scripts.borrow().iter() {
            let item = script.item(self.runs.is_running(&script.path));
            visit(&Item { setting: Some(SETTING), ..item });
        }
    }
}

struct ScriptHandler {
    scripts: Scripts,
    chosen: Shared<Option<Script>>,
    runs: Runs,
}

impl ItemHandler for ScriptHandler {
    fn primary(&self) -> &'static str {
        "Run Script"
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let found = self.scripts.borrow().iter().find(|script| script.path == item.path).cloned();
        let Some(script) = found else { return };
        if script.input.is_some() && !self.runs.is_running(&script.path) {
            *self.chosen.borrow_mut() = Some(script);
            return launcher.go_to(input::NAME, String::new(), window, cx);
        }
        if !script.needs_confirmation || self.runs.is_running(&script.path) {
            return self.runs.open(&script, "", launcher, window, cx);
        }
        let (title, message) = (format!("Run {}?", script.name), script.description.clone());
        let runs = self.runs.clone();
        let confirm = Rc::new(move |launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>| {
            runs.open(&script, "", launcher, window, cx);
        });
        launcher.ask(Question { item: item.clone(), title, message, button: "Run", confirm }, cx);
    }

    fn actions(&self, item: &Item) -> Vec<Action> {
        let path = item.path.clone();
        let edit = Action::new("Edit Script", "pencil", move |launcher, window, cx| {
            launcher.open_target(&path, window, cx);
        });
        vec![edit, Action::show_in_explorer(&item.path), Action::delete_file("Delete Script", item)]
    }
}
