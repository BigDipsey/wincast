use std::rc::Rc;

use gpui_kit::component::input::{Input, InputState, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::Book;
use crate::core::{Header, Launcher, Screen};
use crate::storage::Entry;
use crate::ui::theme::*;

const ONE_LINE: f32 = 64.;
const MANY_LINES: f32 = 160.;

pub struct Form {
    book: Rc<Book>,
    old_name: Option<String>,
    name: Entity<InputState>,
    keyword: Entity<InputState>,
    text: Entity<TextareaState>,
}

impl Form {
    pub fn new(book: Rc<Book>, entry: Option<Entry>, window: &mut Window, cx: &mut Context<Launcher>) -> Self {
        let old_name = entry.as_ref().map(|entry| entry.name.clone());
        let entry = entry.unwrap_or_default();
        let form = Form {
            old_name,
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Name").default_value(entry.name)),
            keyword: cx
                .new(|cx| InputState::new(window, cx).placeholder("Optional, like gh").default_value(entry.keyword)),
            text: cx.new(|cx| TextareaState::new(window, cx).placeholder(book.example).default_value(entry.text)),
            book,
        };
        form.name.update(cx, |input, cx| input.focus(window, cx));
        form
    }

    fn entry(&self, cx: &App) -> Result<Entry, &'static str> {
        let trimmed = |input: &Entity<InputState>| input.read(cx).value().trim().to_string();
        let entry = Entry {
            name: trimmed(&self.name),
            keyword: trimmed(&self.keyword),
            text: self.text.read(cx).value().to_string(),
        };
        let is_renamed = self.old_name.as_deref() != Some(entry.name.as_str());
        if is_renamed && self.book.entries.borrow().get(&entry.name).is_some() {
            return Err("This name is already used");
        }
        if entry.name.is_empty() || entry.text.trim().is_empty() {
            return Err("Name and text can't be empty");
        }
        Ok(entry)
    }

    fn fields(&self, cx: &App) -> [FocusHandle; 3] {
        [self.name.focus_handle(cx), self.keyword.focus_handle(cx), self.text.focus_handle(cx)]
    }
}

impl Screen for Form {
    fn header(&self) -> Header {
        let verb = if self.old_name.is_some() { "Edit" } else { "Create" };
        Header::Title(format!("{verb} {}", self.book.noun))
    }

    fn primary(&self) -> &'static str {
        "Save"
    }

    fn primary_needs_ctrl(&self) -> bool {
        self.book.has_many_lines
    }

    fn submit(&self, _: String, launcher: &mut Launcher, window: &mut Window, cx: &mut Context<Launcher>) {
        match self.entry(cx) {
            Ok(entry) => {
                self.book.entries.borrow_mut().save(self.old_name.as_deref(), entry);
                launcher.go_to(self.book.title, String::new(), window, cx);
            }
            Err(problem) => launcher.say(problem, cx),
        }
    }

    fn key(
        &self,
        stroke: &Keystroke,
        launcher: &mut Launcher,
        window: &mut Window,
        cx: &mut Context<Launcher>,
    ) -> bool {
        let fields = self.fields(cx);
        let at = fields.iter().position(|field| field.is_focused(window)).unwrap_or(0);
        let makes_new_line = at == 2 && self.book.has_many_lines && !stroke.modifiers.control;
        match stroke.key.as_str() {
            "escape" => launcher.close_screen(window, cx),
            "tab" => window.focus(&fields[(at + if stroke.modifiers.shift { 2 } else { 1 }) % 3], cx),
            "enter" if !makes_new_line => self.submit(String::new(), launcher, window, cx),
            _ => return false,
        }
        true
    }

    fn render(&self, _: &mut Context<Launcher>) -> Div {
        let input = |state| Input::new(state).appearance(false).into_any_element();
        let height = if self.book.has_many_lines { MANY_LINES } else { ONE_LINE };
        let text = Textarea::new(&self.text).appearance(false).h(px(height)).into_any_element();
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap_4()
            .pt_6()
            .child(field("Name", input(&self.name)))
            .child(field("Keyword", input(&self.keyword)))
            .child(field(self.book.text_label, text))
    }
}

fn field(label: &'static str, input: AnyElement) -> Div {
    let label = div().w(px(120.)).pt(px(8.)).text_right().text_sm().text_color(rgba(theme().muted)).child(label);
    let input = div()
        .w(px(400.))
        .rounded(px(10.))
        .bg(rgba(theme().cell))
        .border_1()
        .border_color(rgba(theme().line))
        .child(input);
    div().flex().justify_center().gap_4().pr(px(60.)).child(label).child(input)
}
