mod clock;
mod sound;
mod wish;

use std::rc::Rc;
use std::time::Duration;

use chrono::Local;
use gpui_kit::{Context, Task, Window};

use crate::core::{
    Command, Features, Item, ItemHandler, Kind, Launcher, Page, Question, Services, Setting, Shared, Trailing, shared,
};
use crate::storage::Timer;
use crate::ui::theme::ORANGE;
use clock::{Clock, time_of};
use wish::{Wish, countdown, pretty_length};

const NAME: &str = "Timers";
const SETTING: &str = "Timers";
const HELP: &str = "Type timer and a length or a time, for example timer 10m pizza or timer 15:30 call.";
const PRESETS: [&str; 4] = ["5m", "10m", "25m", "1h"];
const TICK: Duration = Duration::from_millis(500);
const TICKS_TO_APPEAR: usize = 4;

pub fn add(features: &mut Features, services: &Services) {
    let command = Command::page("Start Timer", ("timer", ORANGE), "wecker countdown alarm pomodoro eieruhr", NAME);
    services.commands.borrow_mut().add(command.setting(SETTING));
    let setting = Setting::switch("Launcher", SETTING, ("timer", ORANGE)).explain(HELP);
    services.setting_list.borrow_mut().add(setting);
    sound::add(features, services);
    let clock = Clock::load(services.settings.clone());
    features.page(TimerPage { clock: clock.clone(), ticking: shared(None) });
    features.handler(Kind::NewTimer, NewTimerHandler(clock.clone()));
    features.handler(Kind::Timer, TimerHandler(clock.clone()));
    features.on_start(move |_, cx| clock.start(cx));
}

struct TimerPage {
    clock: Clock,
    ticking: Shared<Option<Task<()>>>,
}

impl TimerPage {
    fn tick(&self, cx: &mut Context<Launcher>) {
        if self.ticking.borrow().is_some() {
            return;
        }
        *self.ticking.borrow_mut() = Some(cx.spawn(async move |launcher, cx| {
            let mut ticks = 0;
            loop {
                cx.background_executor().timer(TICK).await;
                let is_visible = launcher.update(cx, |launcher, cx| launcher.show_news(NAME, cx)).unwrap_or(false);
                ticks += 1;
                if !is_visible && ticks > TICKS_TO_APPEAR {
                    return;
                }
            }
        }));
    }
}

impl Page for TimerPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefix(&self) -> Option<&'static str> {
        Some("timer ")
    }

    fn setting(&self) -> Option<&'static str> {
        Some(SETTING)
    }

    fn placeholder(&self) -> &'static str {
        "10m pizza, 1h 30m or 15:30 call..."
    }

    fn find(&self, query: &str, cx: &mut Context<Launcher>) -> Vec<Item> {
        let timers = self.clock.timers();
        if !timers.is_empty() {
            self.tick(cx);
        }
        let query = query.trim();
        let wishes = if query.is_empty() { PRESETS.to_vec() } else { vec![query] };
        let new = wishes.into_iter().filter_map(new_row);
        let running = timers.iter().map(row);
        if query.is_empty() {
            running.chain(new).chain([sound::command_row()]).collect()
        } else {
            new.chain(running).collect()
        }
    }

    fn leave(&self, _: &mut Context<Launcher>) {
        *self.ticking.borrow_mut() = None;
    }
}

fn new_row(text: &str) -> Option<Item> {
    let wish = Wish::read(text, Local::now())?;
    let end = Local::now().timestamp() + wish.seconds;
    let name = if text.contains(':') { format!("Timer until {}", time_of(end)) } else { pretty_length(wish.seconds) };
    Some(Item {
        subtitle: wish.name,
        description: format!("Rings at {}", time_of(end)),
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::NewTimer, name, text)
    })
}

fn row(timer: &Timer) -> Item {
    Item {
        subtitle: format!("Rings at {}", time_of(timer.end)),
        description: countdown((timer.end - Local::now().timestamp()).max(0)),
        trailing: Trailing::Text,
        can_have_hotkey: false,
        ..Item::new(Kind::Timer, timer.name.clone(), id(timer))
    }
}

fn id(timer: &Timer) -> String {
    format!("timer:{}:{}", timer.end, timer.name)
}

struct NewTimerHandler(Clock);

impl ItemHandler for NewTimerHandler {
    fn primary(&self) -> &'static str {
        "Start Timer"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        let Some(wish) = Wish::read(&item.id(), Local::now()) else { return };
        let timer = self.0.add(wish, cx);
        launcher.go_to(NAME, String::new(), window, cx);
        launcher.refresh_and_select(|row| row.path.as_os_str() == id(&timer).as_str(), cx);
        launcher.say("Timer started", cx);
    }
}

struct TimerHandler(Clock);

impl ItemHandler for TimerHandler {
    fn primary(&self) -> &'static str {
        "Stop Timer"
    }

    fn is_permanent(&self) -> bool {
        false
    }

    fn run(&self, item: &Item, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        let Some(timer) = self.0.timers().into_iter().find(|timer| id(timer) == item.id()) else { return };
        let (title, clock) = (format!("Stop {}?", timer.name), self.0.clone());
        let message = format!("It would ring at {}.", time_of(timer.end));
        let confirm = Rc::new(move |launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>| {
            clock.remove(&timer);
            launcher.refresh(cx);
        });
        launcher.ask(Question { item: item.clone(), title, message, button: "Stop", confirm }, cx);
    }
}
