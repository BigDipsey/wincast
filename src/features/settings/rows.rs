use gpui_kit::component::input::Input;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::choices::{OWN, of_look, of_row};
use super::controls::{choice, end, entry, field, open, pressed, row};
use super::sections::{Row, SECTIONS};
use super::view::{Menu, SettingsWindow};
use crate::core::SettingState;
use crate::features::look::{OPTIONS, theme_card};
use crate::platform::LAUNCHER;
use crate::ui::parts::{logo, popup, section_title, switch, tile};
use crate::ui::theme::{PINK, look, theme};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const ICON: f32 = 26.;

impl SettingsWindow {
    pub fn row(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let row = self.content_row(at, cx);
        if !self.is_off(at, cx) {
            return row;
        }
        let cover = div().absolute().inset_0().occlude();
        div().relative().flex_shrink_0().opacity(0.45).child(row).child(cover).into_any_element()
    }

    fn is_off(&self, at: usize, cx: &App) -> bool {
        self.rows[at].can_be_off() && !self.is_searching(cx) && !SECTIONS[self.section].is_on(&self.services)
    }

    fn content_row(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let is_selected = self.selected == Some(at);
        match &self.rows[at] {
            Row::Title(name) => section_title(*name, at == 0).into_any_element(),
            Row::Empty(text) => {
                let text = div().text_sm().text_color(rgba(theme().muted)).child(*text);
                div().flex_1().flex().items_center().justify_center().child(text).into_any_element()
            }
            Row::Version => {
                let name = div().text_lg().font_weight(FontWeight::SEMIBOLD).child(LAUNCHER);
                let version = end(false).child(format!("Version {VERSION}"));
                let about = div().flex_shrink_0().flex().flex_col().items_center().gap_1().pt_4().pb_5();
                about.child(logo(72.)).child(name.pt_2()).child(version).into_any_element()
            }
            Row::Themes => self.themes(is_selected, cx).into_any_element(),
            Row::Look(option) => {
                let row = row(at, is_selected, tile((option.icon, PINK), ICON), option.name, "");
                let row = match self.typing.as_ref().filter(|typing| std::ptr::eq(typing.option, *option)) {
                    Some(typing) => {
                        let field = div().w(px(130.)).rounded(px(6.)).border_1().border_color(rgba(theme().accent));
                        row.child(field.text_xs().child(Input::new(&typing.input).appearance(false)))
                    }
                    None => {
                        let choices = of_look(option);
                        row.child(self.choice(at, choices.label, choices.color, cx))
                    }
                };
                row.on_click(self.run_on_click(at, cx)).into_any_element()
            }
            Row::Main(setting) | Row::Setting(setting) => {
                let row = row(at, is_selected, tile(setting.icon, ICON), setting.name, setting.explanation);
                let end = match setting.state(&self.services.settings.borrow()) {
                    SettingState::Switch(is_on) => switch(is_on),
                    SettingState::Choice { current, .. } => self.choice(at, current, None, cx),
                    SettingState::Action(_) => open(String::new(), is_selected),
                    SettingState::Page(value) => open(value, is_selected),
                };
                row.child(end).on_click(self.run_on_click(at, cx)).into_any_element()
            }
            Row::Hotkey(item) => {
                let label = if item.name == LAUNCHER { "Show WinCast" } else { &item.name };
                let icon = self.launcher.read(cx).icons.show(item, ICON);
                let end = match self.recording.as_ref() {
                    Some(recording) if *recording == item.name => field("Press keys...", true, is_selected),
                    _ if item.description.is_empty() => field("Record Hotkey", false, is_selected),
                    _ => pressed(&item.description, is_selected),
                };
                let row = row(at, is_selected, icon, label.to_string(), "").child(end);
                row.on_click(self.run_on_click(at, cx)).into_any_element()
            }
            Row::Hidden(item) => {
                let icon = self.launcher.read(cx).icons.show(item, ICON);
                let kind = end(is_selected).child(item.description.clone());
                let row = row(at, is_selected, icon, item.name.clone(), "").child(kind);
                row.on_click(self.run_on_click(at, cx)).into_any_element()
            }
        }
    }

    fn run_on_click(&self, at: usize, cx: &mut Context<Self>) -> Box<dyn Fn(&ClickEvent, &mut Window, &mut App)> {
        Box::new(cx.listener(move |this, _, _, cx| {
            this.selected = Some(at);
            this.activate(cx);
        }))
    }

    fn themes(&self, is_selected: bool, cx: &mut Context<Self>) -> Div {
        let current = OPTIONS[0].value(&look());
        let cards = OPTIONS[0].choices.iter().enumerate().map(|(at, (name, value))| {
            let card = theme_card(name, *value == current).id(("theme", at)).h(px(78.));
            card.on_click(cx.listener(move |this, _, _, cx| this.use_look(&OPTIONS[0], value, cx)))
        });
        let cards = div().grid().grid_cols(3).gap_2().children(cards.collect::<Vec<_>>());
        let color = if is_selected { theme().selected } else { theme().tone(0) };
        div().flex_shrink_0().p(px(6.)).rounded(px(16.)).bg(rgba(color)).child(cards)
    }

    fn choice(&self, at: usize, label: String, color: Option<u32>, cx: &mut Context<Self>) -> Div {
        let menu = self.menu.as_ref().filter(|menu| menu.row == at).map(|menu| self.menu(menu, cx));
        div().relative().child(choice(label, color, self.selected == Some(at))).children(menu)
    }

    fn menu(&self, open: &Menu, cx: &mut Context<Self>) -> Div {
        let at = open.row;
        let choices = of_row(&self.rows[at], &self.services);
        let (all, current) = choices.map(|choices| (choices.all, choices.current)).unwrap_or_default();
        let entries = all.into_iter().enumerate().map(|(entry_at, choice)| {
            let value = choice.value;
            entry(entry_at, choice.name, choice.color, current == Some(entry_at), open.entry == entry_at).on_click(
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.pick(at, value, window, cx);
                }),
            )
        });
        let list = popup().w(px(200.)).children(entries.collect::<Vec<_>>());
        let list = list.on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_menu(cx)));
        let list = anchored().anchor(Anchor::TopRight).snap_to_window_with_margin(px(8.)).child(list);
        div().absolute().right_0().top(px(26.)).size_0().child(deferred(list).with_priority(1))
    }

    pub fn primary(&self, cx: &App) -> Option<&'static str> {
        let at = self.selected.filter(|at| !self.is_off(*at, cx))?;
        Some(match self.rows.get(at)? {
            Row::Hotkey(_) => "Record Hotkey",
            Row::Hidden(_) => "Show Again",
            Row::Themes => "Next Theme",
            Row::Look(_) => "Choose",
            Row::Main(setting) | Row::Setting(setting) => match setting.state(&self.services.settings.borrow()) {
                SettingState::Switch(true) => "Turn Off",
                SettingState::Switch(false) => "Turn On",
                SettingState::Choice { .. } => "Choose",
                SettingState::Action(name) => name,
                SettingState::Page(_) => "Open",
            },
            Row::Title(_) | Row::Empty(_) | Row::Version => return None,
        })
    }

    pub fn pick(&mut self, at: usize, value: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.close_menu(cx);
        match self.rows.get(at).cloned() {
            Some(Row::Look(option)) if value == OWN => self.type_value(option, window, cx),
            Some(Row::Look(option)) => self.use_look(option, value, cx),
            Some(Row::Setting(_)) => self.use_setting(at, value, cx),
            _ => {}
        }
    }

    pub fn step(&mut self, is_next: bool, cx: &mut Context<Self>) {
        let Some(at) = self.selected.filter(|at| !self.is_off(*at, cx)) else { return };
        let row = self.rows[at].clone();
        match (&row, of_row(&row, &self.services)) {
            (Row::Themes, _) => self.use_look(&OPTIONS[0], of_look(&OPTIONS[0]).beside(is_next), cx),
            (Row::Look(option), Some(choices)) => self.use_look(option, choices.beside(is_next), cx),
            (Row::Setting(_), Some(choices)) => self.use_setting(at, choices.beside(is_next), cx),
            (Row::Setting(setting) | Row::Main(setting), None) => {
                let state = setting.state(&self.services.settings.borrow());
                if matches!(state, SettingState::Switch(_)) {
                    self.use_setting(at, if is_next { "On" } else { "Off" }, cx);
                }
            }
            _ => {}
        }
    }

    pub fn activate(&mut self, cx: &mut Context<Self>) {
        let Some(at) = self.selected.or_else(|| self.rows.iter().position(Row::can_be_selected)) else { return };
        self.selected = Some(at);
        if self.is_off(at, cx) {
            return cx.notify();
        }
        match self.rows[at].clone() {
            Row::Hotkey(item) => self.record(item.name, cx),
            Row::Hidden(_) => self.show_again(at, cx),
            Row::Look(_) => self.toggle_menu(at, cx),
            Row::Themes => self.step(true, cx),
            Row::Setting(setting) | Row::Main(setting) => {
                let state = setting.state(&self.services.settings.borrow());
                match state {
                    SettingState::Switch(is_on) => self.use_setting(at, if is_on { "Off" } else { "On" }, cx),
                    SettingState::Action(_) => self.use_setting(at, "", cx),
                    SettingState::Page(_) => self.open_page(setting.name, cx),
                    SettingState::Choice { .. } => self.toggle_menu(at, cx),
                }
            }
            Row::Title(_) | Row::Empty(_) | Row::Version => {}
        }
    }
}
