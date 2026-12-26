use std::time::Duration;

use chrono::{DateTime, Local};
use gpui_kit::{Context, Task};

use super::sound::chosen;
use super::wish::{Wish, pretty_length};
use crate::core::{Launcher, Shared, shared};
use crate::platform::{notify, play_sound};
use crate::storage::{Settings, Timer, load_timers, save_timers};

const LONGEST_PAUSE: i64 = 10;
const LATE: i64 = 60;

#[derive(Clone)]
pub struct Clock {
    timers: Shared<Vec<Timer>>,
    waiting: Shared<Option<Task<()>>>,
    settings: Shared<Settings>,
}

impl Clock {
    pub fn load(settings: Shared<Settings>) -> Self {
        Clock { timers: shared(load_timers()), waiting: shared(None), settings }
    }

    pub fn timers(&self) -> Vec<Timer> {
        self.timers.borrow().clone()
    }

    pub fn add(&self, wish: Wish, cx: &mut Context<Launcher>) -> Timer {
        let name = if wish.name.is_empty() { format!("{} timer", pretty_length(wish.seconds)) } else { wish.name };
        let timer = Timer { name, end: Local::now().timestamp() + wish.seconds, seconds: wish.seconds };
        self.change(|timers| {
            timers.push(timer.clone());
            timers.sort_by_key(|timer| timer.end);
        });
        self.start(cx);
        timer
    }

    pub fn remove(&self, timer: &Timer) {
        self.change(|timers| timers.retain(|other| other != timer));
    }

    fn change(&self, change: impl FnOnce(&mut Vec<Timer>)) {
        change(&mut self.timers.borrow_mut());
        save_timers(&self.timers.borrow());
    }

    pub fn start(&self, cx: &mut Context<Launcher>) {
        let clock = self.clone();
        let waiting = cx.spawn(async move |_, cx| {
            while let Some(next) = clock.next_end() {
                let left = next - Local::now().timestamp();
                if left > 0 {
                    cx.background_executor().timer(Duration::from_secs(left.min(LONGEST_PAUSE) as u64)).await;
                } else {
                    let news = clock.finish(Local::now().timestamp());
                    let sound = chosen(&clock.settings.borrow());
                    if let Some(sound) = &sound {
                        play_sound(sound);
                    }
                    let show = move || news.iter().for_each(|(title, text)| notify(title, text, sound.is_none()));
                    cx.background_executor().spawn(async move { show() }).await;
                }
            }
        });
        *self.waiting.borrow_mut() = Some(waiting);
    }

    fn next_end(&self) -> Option<i64> {
        self.timers.borrow().first().map(|timer| timer.end)
    }

    fn finish(&self, now: i64) -> Vec<(String, String)> {
        let mut news = Vec::new();
        self.change(|timers| {
            let count = timers.iter().take_while(|timer| timer.end <= now).count();
            news = timers.drain(..count).map(|timer| (timer.name.clone(), news_of(&timer, now))).collect();
        });
        news
    }
}

fn news_of(timer: &Timer, now: i64) -> String {
    if now - timer.end < LATE { "Time is up".to_string() } else { format!("Time was up at {}", time_of(timer.end)) }
}

pub fn time_of(timestamp: i64) -> String {
    DateTime::from_timestamp(timestamp, 0)
        .map(|time| time.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_default()
}
