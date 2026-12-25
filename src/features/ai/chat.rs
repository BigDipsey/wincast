use std::rc::Rc;

use gpui_kit::component::text::TextView;
use gpui_kit::prelude::*;
use gpui_kit::*;

use super::conversation::{Conversation, Conversations};
use super::{CHATS, NAME, ask_assistant};
use crate::core::{Action, Header, Launcher, Screen};
use crate::storage::Turn;
use crate::ui::theme::*;

pub struct Chat {
    conversation: Rc<Conversation>,
    conversations: Rc<Conversations>,
    scroll: ScrollHandle,
}

impl Chat {
    pub fn new(conversation: Rc<Conversation>, conversations: Rc<Conversations>) -> Self {
        let scroll = ScrollHandle::new();
        scroll.scroll_to_bottom();
        Chat { conversation, conversations, scroll }
    }

    fn ask(&self, question: String, launcher: &Launcher, cx: &mut Context<Launcher>) {
        self.conversation.stop();
        self.conversation.turns.borrow_mut().push(Turn { question, ..Turn::default() });
        self.conversations.put_first(&self.conversation);
        self.conversations.save();
        self.scroll.scroll_to_bottom();
        let pieces = ask_assistant(&self.conversation.turns.borrow(), &launcher.services.settings.borrow());
        let (scroll, conversations) = (self.scroll.clone(), self.conversations.clone());
        self.conversation.listen(pieces, cx, move || scroll.scroll_to_bottom(), move || conversations.save());
        cx.notify();
    }
}

fn render(turn: &Turn, id: String) -> [Div; 2] {
    let question =
        div().max_w(px(480.)).px_3().py_2().rounded(px(12.)).bg(rgba(theme().selected)).child(turn.question.clone());
    let answer = if turn.answer.is_empty() {
        div().text_color(rgba(theme().muted)).child("Thinking...").into_any_element()
    } else {
        TextView::markdown(SharedString::from(id), turn.answer.clone()).selectable(true).into_any_element()
    };
    [div().flex().flex_shrink_0().justify_end().child(question), div().flex_shrink_0().child(answer)]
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
            self.ask(text, launcher, cx);
        }
    }

    fn actions(&self) -> Vec<Action> {
        let answer = self.conversation.turns.borrow().last().map(|turn| turn.answer.clone());
        let mut actions = vec![Action::copy("Copy Answer", answer.unwrap_or_default())];
        if self.conversation.is_answering() {
            let (conversation, conversations) = (self.conversation.clone(), self.conversations.clone());
            actions.push(Action::new("Stop Answer", "circle-stop", move |_, _, cx| {
                conversation.stop();
                conversations.save();
                cx.notify();
            }));
        }
        let conversations = self.conversations.clone();
        actions.push(Action::new("New Chat", "square-pen", move |launcher, window, cx| {
            launcher.show_screen(Rc::new(Chat::new(Rc::default(), conversations.clone())), window, cx);
        }));
        actions.push(Action::new(CHATS, "messages-square", |launcher, window, cx| {
            launcher.go_to(CHATS, String::new(), window, cx);
        }));
        actions
    }

    fn render(&self, _: &mut Context<Launcher>) -> Div {
        let view = div().flex_1().min_h_0();
        let turns = self.conversation.turns.borrow();
        if turns.is_empty() {
            let hint =
                div().flex().flex_col().items_center().gap_3().pt(px(110.)).text_sm().text_color(rgba(theme().muted));
            return view.child(hint.child(tile(("sparkles", PURPLE), 48.)).child("Ask Claude anything"));
        }
        let chat = Rc::as_ptr(&self.conversation);
        let lines = turns.iter().enumerate().flat_map(|(at, turn)| render(turn, format!("answer {chat:p} {at}")));
        let scroll = div().id("chat").size_full().overflow_y_scroll().track_scroll(&self.scroll);
        view.child(scroll.flex().flex_col().gap_4().px_5().pt_1().pb_6().text_sm().children(lines))
    }
}
