use std::path::Path;

use gpui_kit::*;

use crate::core::{Item, Launcher};
use crate::platform;
use crate::ui::theme::theme;

impl Launcher {
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(question) = self.question.take() {
            return (question.confirm)(self, window, cx);
        }
        if let Some(entry) = self.menu {
            return self.run_action(entry, window, cx);
        }
        if let Some(screen) = self.screen.clone() {
            return screen.submit(self, window, cx);
        }
        if let Some(item) = self.current().cloned() {
            self.run(&item, window, cx);
        }
    }

    pub fn run(&mut self, item: &Item, window: &mut Window, cx: &mut Context<Self>) {
        let Some(handler) = self.features.handlers.get(&item.kind).cloned() else { return };
        if handler.counts_usage() {
            self.services.usage.borrow_mut().add(&item.path);
        }
        handler.run(item, self, window, cx);
    }

    pub fn run_by_name(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let found = self.services.catalog.borrow().find_by_name(name);
        let Some(item) = found else {
            eprintln!("Nothing called {name}");
            return;
        };
        self.go_to_start(window, cx);
        self.run(&item, window, cx);
        if !self.is_at_start() || self.question.is_some() || self.notice.is_some() {
            self.show(window);
        }
    }

    pub fn run_soon(&self, name: &'static str, cx: &mut Context<Self>) {
        let (window, launcher) = (self.window, cx.entity());
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                launcher.update(cx, |launcher, cx| launcher.run_by_name(name, window, cx));
            });
        });
    }

    pub fn primary(&self) -> Option<&'static str> {
        if let Some(screen) = &self.screen {
            return Some(screen.primary());
        }
        Some(self.features.handlers.get(&self.current()?.kind)?.primary())
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.screen.as_ref().is_some_and(|screen| screen.is_kept()) {
            return self.show(window);
        }
        self.go_to_start(window, cx);
        for open in self.features.opens.clone() {
            open(self, cx);
        }
        self.show(window);
    }

    pub fn show(&self, window: &mut Window) {
        let theme = theme();
        platform::keep_memory();
        platform::show_window(window, theme.size(), theme.spot);
    }

    pub fn hide(&self, window: &mut Window) {
        platform::hide_window(window);
        platform::free_memory_when_unused();
    }

    pub fn is_unused(&self, cx: &App) -> bool {
        cx.active_window().is_none() && self.screen.is_none()
    }

    pub fn say(&mut self, notice: impl Into<String>, cx: &mut Context<Self>) {
        self.notice = Some(notice.into());
        cx.notify();
    }

    pub fn finish(&mut self, result: Result<(), String>, window: &mut Window, cx: &mut Context<Self>) {
        match result {
            Ok(()) => self.hide(window),
            Err(error) => self.say(error, cx),
        }
    }

    pub fn finish_later(
        &self,
        work: impl FnOnce() -> Result<(), String> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let working = cx.background_executor().spawn(async move { work() });
        cx.spawn_in(window, async move |launcher, cx| {
            let result = working.await;
            let _ = launcher.update_in(cx, |launcher, window, cx| launcher.finish(result, window, cx));
        })
        .detach();
    }

    pub fn open_target(&mut self, target: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let result = open::that_detached(target).map_err(|error| format!("Could not open it: {error}"));
        self.finish(result, window, cx);
    }

    pub fn copy(&mut self, text: String, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.say("Copied to Clipboard", cx);
    }

    pub fn paste(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        platform::paste();
        self.hide(window);
    }
}
