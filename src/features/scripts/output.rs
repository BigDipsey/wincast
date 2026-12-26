use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::run::{Run, State};
use crate::core::{Launcher, Screen, Shared};
use crate::ui::theme::{RED, theme};

const STEP: f32 = 60.;
const NEAR: f32 = 40.;

pub struct Output {
    run: Shared<Run>,
    scroll: ScrollHandle,
}

impl Output {
    pub fn new(run: Shared<Run>) -> Self {
        let scroll = ScrollHandle::new();
        scroll.scroll_to_bottom();
        Output { run, scroll }
    }

    fn follow(&self) {
        let left = self.scroll.max_offset().y + self.scroll.offset().y;
        if left < px(NEAR) {
            self.scroll.scroll_to_bottom();
        }
    }

    fn scroll_by(&self, distance: f32) {
        let offset = self.scroll.offset();
        let y = (offset.y + px(distance)).clamp(-self.scroll.max_offset().y, px(0.));
        self.scroll.set_offset(point(offset.x, y));
    }
}

impl Screen for Output {
    fn title(&self) -> String {
        let run = self.run.borrow();
        let state = match run.state {
            State::Running => "Running".to_string(),
            State::Done => "Done".to_string(),
            State::Failed(Some(code)) => format!("Failed with code {code}"),
            State::Failed(None) => "Failed".to_string(),
            State::Stopped => "Stopped".to_string(),
        };
        format!("{}  \u{b7}  {state}", run.script.name)
    }

    fn primary(&self) -> &'static str {
        if self.run.borrow().state == State::Running { "Stop" } else { "Copy Output" }
    }

    fn submit(&self, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        if self.run.borrow().state == State::Running {
            self.run.borrow_mut().stop();
            return cx.notify();
        }
        cx.write_to_clipboard(ClipboardItem::new_string(self.run.borrow().text()));
        launcher.close_screen(window, cx);
        launcher.hide(window);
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
            "up" => self.scroll_by(STEP),
            "down" => self.scroll_by(-STEP),
            "pageup" => self.scroll_by(STEP * 5.),
            "pagedown" => self.scroll_by(-STEP * 5.),
            _ => return false,
        }
        cx.notify();
        true
    }

    fn is_kept(&self) -> bool {
        self.run.borrow().state == State::Running
    }

    fn render(&self, cx: &mut Context<Launcher>) -> Div {
        self.follow();
        let run = self.run.borrow();
        let color = if matches!(run.state, State::Failed(_)) { theme().readable(RED) } else { theme().text };
        let lines = run.lines.iter().map(|line| div().min_h(px(18.)).child(line.clone()));
        let empty = if run.state == State::Running { "Waiting for output..." } else { "No output" };
        let list = div()
            .id("output")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px_4()
            .pb(px(26.))
            .text_xs()
            .font_family(cx.theme().mono_font_family.clone())
            .text_color(rgba(color))
            .children(lines)
            .when(run.lines.is_empty(), |list| list.child(div().text_color(rgba(theme().muted)).child(empty)));
        div().flex_1().min_h_0().child(list)
    }
}
