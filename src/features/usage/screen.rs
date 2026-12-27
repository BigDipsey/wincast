use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::*;

use super::history::History;
use crate::core::{Launcher, Screen};
use crate::features::processes::{Program, busiest, open_processes, size};
use crate::platform::{DeviceReader, DeviceUsage, ProcessReader};
use crate::ui::parts::tile;
use crate::ui::theme::*;

const FIRST_PAUSE: Duration = Duration::from_millis(300);
const PAUSE: Duration = Duration::from_secs(1);
const READS_TO_APPEAR: usize = 3;
const LEAST_TRAFFIC: f32 = 100_000.;
const FULL: f32 = 0.9;
const CHART: f32 = 34.;
const MOST_DISKS: usize = 3;
const MOST_PROGRAMS: usize = 4;

#[derive(Default)]
struct State {
    usage: DeviceUsage,
    programs: Vec<Program>,
    cpu: History,
    memory: History,
    traffic: History,
}

pub struct UsageScreen(Rc<RefCell<State>>);

impl UsageScreen {
    pub fn new(cx: &mut Context<Launcher>) -> Self {
        let state = Rc::new(RefCell::new(State::default()));
        watch(Rc::downgrade(&state), cx);
        UsageScreen(state)
    }
}

fn watch(state: Weak<RefCell<State>>, cx: &mut Context<Launcher>) {
    cx.spawn(async move |launcher, cx| {
        let start = cx.background_executor().spawn(async { Some((DeviceReader::new()?, ProcessReader::default())) });
        let Some(mut readers) = start.await else { return };
        let (mut pause, mut reads) = (FIRST_PAUSE, 0);
        loop {
            cx.background_executor().timer(pause).await;
            let read = cx.background_executor().spawn(async move {
                let news = (readers.0.read(), busiest(&mut readers.1, MOST_PROGRAMS));
                (readers, news)
            });
            let (used, (usage, programs)) = read.await;
            readers = used;
            let Some(state) = state.upgrade() else { return };
            state.borrow_mut().add(usage, programs);
            let is_visible = launcher.update(cx, |_, cx| {
                cx.notify();
                cx.active_window().is_some()
            });
            reads += 1;
            if !is_visible.unwrap_or(false) && reads > READS_TO_APPEAR {
                return;
            }
            pause = PAUSE;
        }
    })
    .detach();
}

impl State {
    fn add(&mut self, usage: DeviceUsage, programs: Vec<Program>) {
        self.cpu.add(usage.cpu);
        self.memory.add(share(usage.used_memory, usage.total_memory) * 100.);
        self.traffic.add((usage.received + usage.sent) as f32);
        self.usage = usage;
        self.programs = programs;
    }
}

impl Screen for UsageScreen {
    fn title(&self) -> String {
        "System Usage".to_string()
    }

    fn primary(&self) -> &'static str {
        "Show Processes"
    }

    fn submit(&self, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        open_processes(launcher, window, cx);
    }

    fn key(
        &self,
        stroke: &Keystroke,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) -> bool {
        match stroke.key.as_str() {
            "escape" => launcher.close_screen(window, cx),
            "enter" => self.submit(launcher, window, cx),
            _ => return false,
        }
        true
    }

    fn render(&self, _: &mut Context<Launcher>) -> Div {
        let state = self.0.borrow();
        let usage = &state.usage;
        let memory = share(usage.used_memory, usage.total_memory);
        let cpu = card(("cpu", BLUE), "CPU", format!("{:.0} %", usage.cpu), usage.cpu_name.clone());
        let used = format!("{} of {}", size(usage.used_memory), size(usage.total_memory));
        let ram = card(("memory-stick", GREEN), "Memory", format!("{:.0} %", memory * 100.), used);
        let total = format!("{}/s", size(usage.received + usage.sent));
        let ways = format!("\u{2193} {}/s   \u{2191} {}/s", size(usage.received), size(usage.sent));
        let network = card(("wifi", CYAN), "Network", total, ways);
        let line = || div().flex().gap_2();
        let disks = usage.disks.iter().take(MOST_DISKS).map(|disk| {
            let used = format!("{} of {}", size(disk.used), size(disk.total));
            bar(disk.name.clone(), used, share(disk.used, disk.total))
        });
        let programs = state.programs.iter().map(|program| {
            let used = format!("{:.1} %  \u{b7}  {}", program.cpu, size(program.memory));
            row(program.name.clone(), used)
        });
        let up = row("Running for".to_string(), uptime(usage.uptime));
        let list = div()
            .id("usage")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_2()
            .px_4()
            .pb(px(24.))
            .child(
                line()
                    .child(cpu.child(chart(state.cpu.heights(100.), BLUE)))
                    .child(ram.child(chart(state.memory.heights(100.), GREEN)))
                    .child(network.child(chart(state.traffic.heights(LEAST_TRAFFIC), CYAN))),
            )
            .child(
                line()
                    .items_start()
                    .child(panel(("activity", ORANGE), "Busiest Programs").children(programs))
                    .child(panel(("hard-drive", INDIGO), "Disks").children(disks).child(up)),
            );
        div().flex_1().min_h_0().child(list)
    }
}

fn panel(icon: (&'static str, u32), name: &'static str) -> Div {
    let title = div().flex().items_center().gap_2().child(tile(icon, 22.));
    let title = title.child(div().text_sm().font_weight(FontWeight::MEDIUM).child(name));
    let panel = div().flex_1().min_w_0().flex().flex_col().gap(px(6.)).p_3().rounded(px(12.));
    panel.bg(rgba(theme().cell)).text_xs().child(title)
}

fn card(icon: (&'static str, u32), name: &'static str, value: String, details: String) -> Div {
    let value = div().text_2xl().font_weight(FontWeight::SEMIBOLD).child(value);
    let details = div().h(px(16.)).truncate().text_color(rgba(theme().muted)).child(details);
    panel(icon, name).child(value).child(details)
}

fn chart(heights: Vec<f32>, color: u32) -> Div {
    let color = theme().readable(color);
    let bars = heights.into_iter().map(|height| {
        let height = (height * CHART).max(1.);
        div().flex_1().h(px(height)).rounded(px(1.)).bg(rgba(color))
    });
    div().mt_1().h(px(CHART)).flex().items_end().gap(px(1.)).children(bars)
}

fn row(name: String, value: String) -> Div {
    let value = div().flex_shrink_0().text_color(rgba(theme().muted)).child(value);
    div().flex().justify_between().gap_3().child(div().min_w_0().truncate().child(name)).child(value)
}

fn bar(name: String, value: String, share: f32) -> Div {
    let color = theme().readable(if share > FULL { RED } else { INDIGO });
    let filled = div().h_full().w(relative(share)).rounded_full().bg(rgba(color));
    let bar = div().h(px(5.)).w_full().rounded_full().bg(rgba(theme().selected)).child(filled);
    div().flex().flex_col().gap(px(4.)).child(row(name, value)).child(bar)
}

fn share(part: u64, all: u64) -> f32 {
    if all == 0 { 0. } else { (part as f32 / all as f32).clamp(0., 1.) }
}

fn uptime(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86400, seconds / 3600 % 24, seconds / 60 % 60);
    match (days, hours) {
        (0, 0) => format!("{minutes} min"),
        (0, _) => format!("{hours} h {minutes} min"),
        _ => format!("{days} d {hours} h"),
    }
}

#[cfg(test)]
mod tests {
    use super::{share, uptime};

    #[test]
    fn writes_the_uptime() {
        assert_eq!(
            (uptime(59 * 60), uptime(3700), uptime(90_000)),
            ("59 min".into(), "1 h 1 min".into(), "1 d 1 h".into())
        );
        assert_eq!((share(1, 2), share(1, 0)), (0.5, 0.));
    }
}
