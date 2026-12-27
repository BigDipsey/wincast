use gpui_kit::component::TitleBar;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::choices::of_row;
use super::keys::{self, read};
use super::sections::{GENERAL, Row, SECTIONS, beside, found, section_of};
use crate::core::{Launcher, SETTINGS, Services};
use crate::features::look::{LookOption, apply};
use crate::platform;
use crate::ui::parts::{PILL, fade, key, key_icon, line, pill, section_title, symbol, tile};
use crate::ui::theme::{RED, theme};

const SIZE: (f32, f32) = (860., 640.);
const SMALLEST: (f32, f32) = (640., 420.);
const SIDEBAR: f32 = 220.;
const HEADER: f32 = 56.;
const BAR: f32 = 48.;
const SOLID: u32 = 0xff;
const TOO_SIMPLE: &str = "Hold Ctrl, Alt or Win, or use F1 to F12";

struct Opened {
    window: AnyWindowHandle,
    view: WeakEntity<SettingsWindow>,
}

impl Global for Opened {}

pub struct Typing {
    pub option: &'static LookOption,
    pub input: Entity<InputState>,
}

pub struct Menu {
    pub row: usize,
    pub entry: usize,
}

pub struct SettingsWindow {
    pub launcher: Entity<Launcher>,
    pub services: Services,
    pub section: usize,
    pub rows: Vec<Row>,
    pub selected: Option<usize>,
    pub recording: Option<String>,
    pub typing: Option<Typing>,
    pub menu: Option<Menu>,
    notice: Option<(String, bool)>,
    search: Entity<InputState>,
    scroll: ScrollHandle,
    sections: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}

pub fn open(section: usize, record: Option<String>, cx: &mut Context<Launcher>) {
    let launcher = cx.entity();
    cx.defer(move |cx| {
        let record = std::rc::Rc::new(record);
        if let Some(opened) = cx.try_global::<Opened>() {
            let (window, view, record) = (opened.window, opened.view.clone(), record.clone());
            let shown = window.update(cx, |_, window, cx| {
                window.activate_window();
                view.update(cx, |view, cx| view.start(section, record.as_ref().clone(), window, cx))
            });
            if matches!(shown, Ok(Ok(()))) {
                return;
            }
        }
        let bounds = WindowBounds::centered(None, size(px(SIZE.0), px(SIZE.1)), cx);
        let options = WindowOptions {
            window_bounds: Some(bounds),
            window_min_size: Some(size(px(SMALLEST.0), px(SMALLEST.1))),
            window_decorations: Some(platform::window_decorations()),
            app_id: Some("wincast".to_string()),
            titlebar: Some(TitlebarOptions { title: Some(SETTINGS.into()), ..TitleBar::title_bar_options() }),
            ..TitleBar::window_options()
        };
        let opening = gpui_kit::open_window(options, cx, move |window, cx| {
            window.set_window_title(SETTINGS);
            let view = cx.new(|cx| SettingsWindow::new(launcher, window, cx));
            view.update(cx, |view, cx| view.start(section, record.as_ref().clone(), window, cx));
            view
        });
        cx.spawn(async move |cx| match opening.await {
            Ok((window, view)) => cx.update(|cx| {
                cx.set_global(Opened { window, view: view.downgrade() });
                let _ = window.update(cx, |_, window, _| window.activate_window());
            }),
            Err(error) => eprintln!("could not open the settings: {error:#}"),
        })
        .detach();
    });
}

impl SettingsWindow {
    fn new(launcher: Entity<Launcher>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search settings..."));
        let typed = cx.subscribe_in(&search, window, |this, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.selected = None;
                this.fill(cx);
            }
        });
        let focus = cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.stop_recording(cx);
            }
        });
        let (view, own) = (cx.weak_entity(), window.window_handle());
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == own {
                let used = view.update(cx, |this, cx| this.key(&event.keystroke, window, cx));
                if used.unwrap_or(false) {
                    cx.stop_propagation();
                }
            }
        });
        let icons = cx.observe(&launcher, |_, _, cx| cx.notify());
        let closed = cx.on_release(|this, _| this.services.hotkeys.borrow_mut().register());
        SettingsWindow {
            services: launcher.read(cx).services.clone(),
            launcher,
            section: GENERAL,
            rows: Vec::new(),
            selected: None,
            recording: None,
            typing: None,
            menu: None,
            notice: None,
            search,
            scroll: ScrollHandle::new(),
            sections: ScrollHandle::new(),
            _subscriptions: vec![typed, focus, keys, icons, closed],
        }
    }

    fn start(&mut self, section: usize, record: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let section = record.as_ref().map_or(section, |name| section_of(name, &self.services));
        self.show(section, window, cx);
        let is_wanted = |row: &Row| matches!(row, Row::Hotkey(item) if Some(&item.name) == record.as_ref());
        if let Some(name) = &record {
            self.search.update(cx, |search, cx| search.set_value(name.clone(), window, cx));
            self.fill(cx);
            self.selected = self.rows.iter().position(is_wanted);
            self.record(name.clone(), cx);
        }
    }

    fn show(&mut self, section: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_recording(cx);
        let is_down = section >= self.section;
        self.menu = None;
        (self.section, self.selected, self.notice, self.typing) = (section, None, None, None);
        self.search.update(cx, |search, cx| {
            search.set_value("", window, cx);
            search.focus(window, cx);
        });
        self.scroll.scroll_to_item(0);
        let titles = (1..=section).filter(|at| SECTIONS[*at].group != SECTIONS[at - 1].group).count();
        let place = section + titles;
        self.sections.scroll_to_item(if is_down { place + 1 } else { place.saturating_sub(1) });
        self.fill(cx);
    }

    fn query(&self, cx: &App) -> String {
        self.search.read(cx).value().trim().to_lowercase()
    }

    pub fn fill(&mut self, cx: &mut Context<Self>) {
        let query = self.query(cx);
        self.menu = None;
        self.rows = match query.is_empty() {
            true => SECTIONS[self.section].rows("", &self.services),
            false => found(&query, &self.services),
        };
        let with_icons: Vec<_> = self
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Hotkey(item) | Row::Hidden(item) => Some(item.clone()),
                _ => None,
            })
            .collect();
        self.selected = self.rows.iter().position(Row::can_be_selected);
        self.launcher.update(cx, |launcher, cx| {
            let missing = launcher.icons.missing(&with_icons);
            launcher.load_icons(missing, cx);
        });
        cx.notify();
    }

    pub fn tell(&mut self, result: Result<Option<String>, String>, cx: &mut Context<Self>) {
        self.notice = match result {
            Ok(notice) => notice.map(|notice| (notice, false)),
            Err(error) => Some((error, true)),
        };
        cx.notify();
    }

    pub fn use_look(&mut self, option: &'static LookOption, value: &str, cx: &mut Context<Self>) {
        let result = apply(option, value, cx);
        cx.refresh_windows();
        self.tell(result.map(|()| None), cx);
    }

    pub fn use_setting(&mut self, at: usize, value: &str, cx: &mut Context<Self>) {
        let Some(Row::Setting(setting) | Row::Main(setting)) = self.rows.get(at) else { return };
        let setting = setting.clone();
        let result = self.launcher.update(cx, |launcher, cx| {
            let result = setting.set(value, launcher, cx);
            launcher.refresh_from_background(cx);
            result
        });
        cx.refresh_windows();
        self.tell(result, cx);
    }

    pub fn open_page(&mut self, page: &'static str, cx: &mut Context<Self>) {
        let launcher = self.launcher.clone();
        let window = launcher.read(cx).window;
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| {
                launcher.update(cx, |launcher, cx| {
                    launcher.go_to(page, String::new(), window, cx);
                    launcher.show(window);
                });
            });
        });
    }

    pub fn record(&mut self, name: String, cx: &mut Context<Self>) {
        self.services.hotkeys.borrow_mut().pause();
        self.recording = Some(name);
        self.notice = Some(("Press the new keys. Backspace removes them, Esc cancels".to_string(), false));
        cx.notify();
    }

    fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.recording.take().is_some() {
            self.services.hotkeys.borrow_mut().register();
            self.notice = None;
            cx.notify();
        }
    }

    fn save_keys(&mut self, name: &str, keys: Option<String>, cx: &mut Context<Self>) {
        let result = self.services.hotkeys.borrow_mut().set(name, keys);
        self.recording = None;
        self.fill(cx);
        self.selected = self.rows.iter().position(|row| matches!(row, Row::Hotkey(item) if item.name == name));
        self.tell(result.map(|()| None), cx);
        self.launcher.update(cx, |_, cx| cx.notify());
    }

    pub fn show_again(&mut self, at: usize, cx: &mut Context<Self>) {
        if let Some(Row::Hidden(item)) = self.rows.get(at) {
            self.services.settings.borrow_mut().show_again(&item.path);
            self.launcher.update(cx, |launcher, cx| launcher.refresh_from_background(cx));
            self.selected = None;
            self.fill(cx);
        }
    }

    pub fn type_value(&mut self, option: &'static LookOption, window: &mut Window, cx: &mut Context<Self>) {
        let value = option.value(&crate::ui::theme::look());
        let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
        input.update(cx, |input, cx| input.focus(window, cx));
        self.typing = Some(Typing { option, input });
        self.notice = Some((format!("{}, then press Enter", option.hint), false));
        cx.notify();
    }

    fn finish_typing(&mut self, is_used: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(typing) = self.typing.take() else { return };
        self.notice = None;
        self.search.update(cx, |search, cx| search.focus(window, cx));
        if is_used {
            let text = typing.input.read(cx).value().to_string();
            match typing.option.read(&text) {
                Some(value) => self.use_look(typing.option, &value, cx),
                None => self.tell(Err(format!("{text} does not fit. {}", typing.option.hint)), cx),
            }
        }
        cx.notify();
    }

    fn key(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if let Some(name) = self.recording.clone() {
            match read(stroke) {
                keys::Input::Cancel => self.stop_recording(cx),
                keys::Input::Remove => self.save_keys(&name, None, cx),
                keys::Input::Keys(keys) => self.save_keys(&name, Some(keys), cx),
                keys::Input::TooSimple => self.tell(Err(TOO_SIMPLE.to_string()), cx),
            }
            return true;
        }
        let key = stroke.key.as_str();
        if self.menu.is_some() {
            self.menu_key(key, window, cx);
            return true;
        }
        if self.typing.is_some() {
            let is_end = matches!(key, "enter" | "escape");
            if is_end {
                self.finish_typing(key == "enter", window, cx);
            }
            return is_end;
        }
        match key {
            "escape" if !self.query(cx).is_empty() => self.show(self.section, window, cx),
            "escape" => window.remove_window(),
            "tab" => self.show(beside(self.section, !stroke.modifiers.shift), window, cx),
            "up" | "down" => self.select(key == "down", cx),
            "left" | "right" if self.query(cx).is_empty() => self.step(key == "right", cx),
            "enter" => self.activate(cx),
            _ => return false,
        }
        true
    }

    fn menu_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(menu) = &self.menu else { return };
        let (row, entry) = (menu.row, menu.entry);
        let all = of_row(&self.rows[row], &self.services).map(|choices| choices.all).unwrap_or_default();
        match key {
            "up" => self.menu = Some(Menu { row, entry: (entry + all.len().max(1) - 1) % all.len().max(1) }),
            "down" => self.menu = Some(Menu { row, entry: (entry + 1) % all.len().max(1) }),
            "enter" | "space" => {
                if let Some(choice) = all.get(entry) {
                    self.pick(row, choice.value, window, cx);
                }
            }
            "escape" | "tab" | "left" | "right" => self.menu = None,
            _ => {}
        }
        cx.notify();
    }

    pub fn toggle_menu(&mut self, row: usize, cx: &mut Context<Self>) {
        let is_open = self.menu.as_ref().is_some_and(|menu| menu.row == row);
        let current = of_row(&self.rows[row], &self.services).and_then(|choices| choices.current);
        self.menu = (!is_open).then(|| Menu { row, entry: current.unwrap_or(0) });
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    pub fn is_searching(&self, cx: &App) -> bool {
        !self.query(cx).is_empty()
    }

    fn select(&mut self, is_down: bool, cx: &mut Context<Self>) {
        let can_be: Vec<usize> = (0..self.rows.len()).filter(|at| self.rows[*at].can_be_selected()).collect();
        let next = match self.selected {
            None => can_be.first(),
            Some(old) if is_down => can_be.iter().find(|at| **at > old).or(can_be.first()),
            Some(old) => can_be.iter().rev().find(|at| **at < old).or(can_be.last()),
        };
        self.selected = next.copied();
        if let Some(at) = self.selected {
            let is_first = can_be.first() == Some(&at);
            self.scroll.scroll_to_item(if is_first {
                0
            } else if is_down {
                at + 1
            } else {
                at - 1
            });
        }
        cx.notify();
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = theme();
        let has_frame = !cfg!(windows) && matches!(window.window_decorations(), Decorations::Server);
        let header = match has_frame {
            true => div().h(px(HEADER)).flex().flex_shrink_0().pl_4().child(self.search()).into_any_element(),
            false => {
                let bar =
                    TitleBar::new().h(px(HEADER)).pl_4().bg(rgba(theme.tone(0))).border_color(rgba(theme.tone(0)));
                bar.child(self.search()).into_any_element()
            }
        };
        let body = div().flex_1().min_h_0().flex().mb(px(BAR)).child(self.sidebar(cx)).child(self.content(cx));
        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgba(theme.background | SOLID))
            .text_color(rgba(theme.text))
            .child(header)
            .child(body)
            .child(fade(f32::from(window.viewport_size().width), false).bottom(px(BAR)))
            .children(self.status())
            .child(self.bar(cx))
    }
}

impl SettingsWindow {
    fn search(&self) -> Div {
        let icon = symbol("search").size(px(18.)).text_color(rgba(theme().muted));
        let icon = div().flex().flex_shrink_0().items_center().justify_center().size(px(24.)).child(icon);
        let input = div().occlude().w(px(420.)).child(Input::new(&self.search).appearance(false));
        div().h_full().flex().items_center().gap_2().text_lg().child(icon).child(input)
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let is_searching = self.is_searching(cx);
        let mut entries: Vec<AnyElement> = Vec::new();
        for (at, section) in SECTIONS.iter().enumerate() {
            if at > 0 && section.group != SECTIONS[at - 1].group {
                entries.push(section_title(section.group, false).into_any_element());
            }
            let entry = line(at == self.section && !is_searching, false)
                .id(("section", at))
                .min_h(px(34.))
                .child(tile(section.icon, 22.))
                .child(section.name)
                .on_click(cx.listener(move |this, _, window, cx| this.show(at, window, cx)));
            entries.push(entry.into_any_element());
        }
        let sidebar = div().id("sections").w(px(SIDEBAR)).flex_shrink_0().h_full().overflow_y_scroll();
        let end = div().flex_shrink_0().h(px(24.));
        sidebar.track_scroll(&self.sections).flex().flex_col().px_2().children(entries).child(end)
    }

    fn content(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let rows: Vec<AnyElement> = (0..self.rows.len()).map(|at| self.row(at, cx)).collect();
        let list = div().id("settings").flex_1().min_w_0().h_full().overflow_y_scroll().track_scroll(&self.scroll);
        let end = div().flex_shrink_0().h(px(24.));
        list.flex().flex_col().px_2().border_l_1().border_color(rgba(theme().line)).children(rows).child(end)
    }

    fn status(&self) -> Option<Div> {
        let (text, is_error) = self.notice.clone()?;
        let color = if is_error { theme().readable(RED) } else { theme().muted };
        let line = div().absolute().bottom(px(8.)).left(px(20.)).h(px(PILL)).flex().items_center().text_xs();
        Some(line.text_color(rgba(color)).child(div().max_w(px(480.)).truncate().child(text)))
    }

    fn bar(&self, cx: &mut Context<Self>) -> Div {
        let primary = self.primary(cx).map(|name| {
            let name = div().font_weight(FontWeight::SEMIBOLD).child(name);
            let open = div().id("primary").flex().items_center().gap_2().child(name);
            open.child(key_icon("corner-down-left", theme())).on_click(cx.listener(|this, _, _, cx| this.activate(cx)))
        });
        let next = div().id("next").flex().items_center().gap_1();
        let next =
            next.child(div().mr_1().text_color(rgba(theme().muted)).child("Next Page")).child(key("Tab", theme()));
        let next = next.on_click(cx.listener(|this, _, window, cx| this.show(beside(this.section, true), window, cx)));
        let bar = pill().absolute().bottom(px(8.)).right(px(8.)).px_3().items_center().gap_4().text_xs();
        bar.children(primary).child(next)
    }
}
