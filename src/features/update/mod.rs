mod release;

use std::time::{Duration, Instant};

use gpui_kit::{AsyncApp, Context, WeakEntity};

use crate::core::{Command, Features, Item, Kind, Launcher, Services, Setting, Shared, shared};
use crate::platform::{announce, installer, update_folder};
use crate::storage::{Settings, load_version, save_version};
use crate::ui::theme::GREEN;
use release::{Release, newer_release};

const NAME: &str = "Update WinCast";
const SETTING: &str = "Updates";
const ASK: &str = "Ask me";
const AUTOMATIC: &str = "Automatic";
const OFF: &str = "Off";
const HELP: &str = "Automatic installs them while WinCast is hidden";
const ICON: (&str, u32) = ("circle-arrow-up", GREEN);
const VERSION: &str = env!("CARGO_PKG_VERSION");
const PAGE: &str = "https://github.com/BigDipsey/wincast/releases/latest";
const TICK: Duration = Duration::from_secs(60);
const LOOK_PAUSE: Duration = Duration::from_secs(6 * 60 * 60);

pub fn add(features: &mut Features, services: &Services) {
    let updater = Updater {
        settings: services.settings.clone(),
        news: services.news.clone(),
        found: shared(None),
        is_busy: shared(false),
    };
    let setting = Setting::choice("General", SETTING, ICON, &[ASK, AUTOMATIC, OFF]).explain(HELP);
    services.setting_list.borrow_mut().add(setting);
    let check = Setting::action("About", "Check for updates", ICON, |launcher, cx| {
        launcher.run_soon(NAME, cx);
        Ok(None)
    });
    services.setting_list.borrow_mut().add(check);
    let run = updater.clone();
    let words = "aktualisieren neue version upgrade check for updates";
    let command = Command::new(NAME, ICON, words, move |_, launcher, _, cx| run.start(launcher, cx));
    services.commands.borrow_mut().add(command);
    features.on_start(move |_, cx| {
        cx.background_executor().spawn(async { finish_last_update() }).detach();
        cx.spawn(async move |launcher, cx| updater.watch(launcher, cx).await).detach();
    });
}

fn finish_last_update() {
    let _ = std::fs::remove_dir_all(update_folder());
    let old = load_version();
    if old.as_deref() == Some(VERSION) {
        return;
    }
    save_version(VERSION);
    if old.is_some() {
        announce("WinCast was updated", &format!("Version {VERSION} is installed. Your settings are unchanged."));
    }
}

#[derive(Clone)]
struct Updater {
    settings: Shared<Settings>,
    news: Shared<Vec<Item>>,
    found: Shared<Option<Release>>,
    is_busy: Shared<bool>,
}

impl Updater {
    async fn watch(&self, launcher: WeakEntity<Launcher>, cx: &mut AsyncApp) {
        let (mut last_look, mut failed) = (None::<Instant>, None);
        loop {
            cx.background_executor().timer(TICK).await;
            let choice = self.settings.borrow().get(SETTING, ASK).to_string();
            if choice == OFF || *self.is_busy.borrow() {
                continue;
            }
            if last_look.is_none_or(|last| last.elapsed() > LOOK_PAUSE) {
                last_look = Some(Instant::now());
                if let Err(error) = self.look(&launcher, cx).await {
                    eprintln!("{error}");
                }
            }
            let release = self.found.borrow().clone();
            let is_wanted = choice == AUTOMATIC && is_unused(&launcher, cx);
            if let Some(release) = release.filter(|release| is_wanted && failed.as_ref() != Some(release)) {
                self.is_busy.replace(true);
                if let Err(error) = self.install(&release, Some(&launcher), cx).await {
                    eprintln!("{error}");
                    failed = Some(release);
                }
                self.is_busy.replace(false);
            }
        }
    }

    fn start(&self, launcher: &mut Launcher, cx: &mut Context<Launcher>) {
        if self.is_busy.replace(true) {
            return launcher.say("WinCast is already working on the update", cx);
        }
        launcher.say("Looking for a new version...", cx);
        let updater = self.clone();
        cx.spawn(async move |launcher, cx| {
            let result = updater.update(&launcher, cx).await;
            updater.is_busy.replace(false);
            tell(&launcher, result.unwrap_or_else(|error| error), cx);
        })
        .detach();
    }

    async fn update(&self, launcher: &WeakEntity<Launcher>, cx: &mut AsyncApp) -> Result<String, String> {
        self.look(launcher, cx).await?;
        let Some(release) = self.found.borrow().clone() else {
            return Ok(format!("WinCast {VERSION} is the newest version"));
        };
        if release.download.is_none() {
            open::that_detached(PAGE).map_err(|error| format!("Could not open {PAGE}: {error}"))?;
            return Ok(format!("Get version {} from the page in your browser", release.version));
        }
        tell(launcher, format!("Installing WinCast {}, it starts again on its own...", release.version), cx);
        self.install(&release, None, cx).await?;
        Ok("WinCast starts again...".to_string())
    }

    async fn look(&self, launcher: &WeakEntity<Launcher>, cx: &mut AsyncApp) -> Result<(), String> {
        let look = || newer_release(VERSION, installer().map(|installer| installer.file));
        let found = cx.background_executor().spawn(async move { look() }).await?;
        *self.news.borrow_mut() = found.iter().map(row).collect();
        *self.found.borrow_mut() = found;
        let _ = launcher.update(cx, |launcher, cx| {
            if launcher.query(cx).is_empty() {
                launcher.show_news("Home", cx);
            }
        });
        Ok(())
    }

    async fn install(
        &self,
        release: &Release,
        silent: Option<&WeakEntity<Launcher>>,
        cx: &mut AsyncApp,
    ) -> Result<(), String> {
        let (download, can_ask) = (release.download.clone(), silent.is_none());
        let load = move || {
            let (installer, download) = installer().zip(download).ok_or("This WinCast can't update itself")?;
            if installer.needs_password && !can_ask {
                return Err("The update needs your password, so it waits for you".to_string());
            }
            Ok((installer.install, download.save(&update_folder())?))
        };
        let (install, file) = cx.background_executor().spawn(async move { load() }).await?;
        if silent.is_none_or(|launcher| is_unused(launcher, cx)) {
            cx.background_executor().spawn(async move { install(&file) }).await?;
            cx.update(|cx| cx.quit());
        }
        Ok(())
    }
}

fn is_unused(launcher: &WeakEntity<Launcher>, cx: &mut AsyncApp) -> bool {
    launcher.update(cx, |launcher, cx| launcher.is_unused(cx)).unwrap_or(false)
}

fn row(release: &Release) -> Item {
    let subtitle = format!("Version {} is ready", release.version);
    Item { section: "New Version", subtitle, ..Item::builtin(Kind::Command, NAME, ICON, "") }
}

fn tell(launcher: &WeakEntity<Launcher>, text: String, cx: &mut AsyncApp) {
    let is_hidden = launcher.update(cx, |launcher, cx| {
        launcher.say(text.clone(), cx);
        cx.active_window().is_none()
    });
    if is_hidden.unwrap_or(false) {
        cx.background_executor().spawn(async move { announce(NAME, &text) }).detach();
    }
}
