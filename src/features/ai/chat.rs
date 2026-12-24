use std::rc::Rc;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;

use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::{Assistant, MODEL, NAME, Piece, Turn};
use crate::core::{Action, Header, Launcher, Screen, Shared, shared};
use crate::ui::theme::*;

const PAUSE: Duration = Duration::from_millis(30);

pub struct Chat {
    assistant: Rc<dyn Assistant>,
    turns: Shared<Vec<Turn>>,
    scroll: ScrollHandle,
    answering: Shared<Option<Task<()>>>,
}

impl Chat {
    pub fn new(assistant: Rc<dyn Assistant>) -> Self {
        Chat { assistant, turns: shared(Vec::new()), scroll: ScrollHandle::new(), answering: shared(None) }
    }

    fn ask(&self, question: String, model: &str, cx: &mut Context<Launcher>) {
        self.turns.borrow_mut().push(Turn { question, ..Turn::default() });
        self.scroll.scroll_to_bottom();
        let pieces = self.assistant.ask(&self.turns.borrow(), model);
        let (turns, scroll) = (self.turns.clone(), self.scroll.clone());
        *self.answering.borrow_mut() = Some(cx.spawn(async move |launcher, cx| {
            loop {
                cx.background_executor().timer(PAUSE).await;
                let mut has_news = false;
                let is_done = loop {
                    match pieces.try_recv() {
                        Ok(piece) => turns.borrow_mut().last_mut().into_iter().for_each(|turn| turn.add(&piece)),
                        Err(error) => break error == TryRecvError::Disconnected,
                    }
                    has_news = true;
                };
                if has_news {
                    scroll.scroll_to_bottom();
                    let _ = launcher.update(cx, |_, cx| cx.notify());
                }
                if is_done {
                    break;
                }
            }
        }));
        cx.notify();
    }
}

impl Turn {
    fn add(&mut self, piece: &Piece) {
        match piece {
            Piece::Text(text) => self.answer.push_str(text),
            Piece::Error(error) => {
                self.has_failed = true;
                self.answer.push_str(&format!("\n\nError: {error}"));
            }
        }
    }

    fn render(&self, at: usize) -> [Div; 2] {
        let question =
            div().max_w(px(480.)).px_3().py_2().rounded(px(12.)).bg(rgba(SELECTED)).child(self.question.clone());
        let answer = if self.answer.is_empty() {
            div().text_color(rgba(MUTED)).child("Thinking...").into_any_element()
        } else {
            TextView::markdown(("answer", at), self.answer.clone()).selectable(true).into_any_element()
        };
        [div().flex().flex_shrink_0().justify_end().child(question), div().flex_shrink_0().child(answer)]
    }
}

impl Screen for Chat {
    fn header(&self) -> Header {
        Header::Field { label: NAME, placeholder: "Ask anything..." }
    }

    fn primary(&self) -> &'static str {
        "Send"
    }

    fn submit(&self, text: String, launcher: &mut Launcher, _: &mut Window, cx: &mut Context<Launcher>) {
        if !text.is_empty() {
            let model = launcher.services.settings.borrow().get(MODEL, self.assistant.models()[0]).to_string();
            self.ask(text, &model, cx);
        }
    }

    fn actions(&self) -> Vec<Action> {
        let answer = self.turns.borrow().last().map(|turn| turn.answer.clone());
        vec![Action::copy("Copy Answer", answer.unwrap_or_default())]
    }

    fn render(&self, _: &mut Context<Launcher>) -> Div {
        let view = div().flex_1().min_h_0();
        let turns = self.turns.borrow();
        if turns.is_empty() {
            let hint = div().flex().flex_col().items_center().gap_3().pt(px(110.)).text_sm().text_color(rgba(MUTED));
            return view.child(hint.child(tile(("sparkles", PURPLE), 48.)).child("Ask Claude anything"));
        }
        let lines = turns.iter().enumerate().flat_map(|(at, turn)| turn.render(at));
        let scroll = div().id("chat").size_full().overflow_y_scroll().track_scroll(&self.scroll);
        view.child(scroll.flex().flex_col().gap_4().px_5().pt_1().pb_6().text_sm().children(lines))
    }
}
