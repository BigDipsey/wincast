use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use gpui_kit::{Context, Task};

use super::Piece;
use crate::core::Launcher;
use crate::storage::{SavedChat, Turn, load_chats, save_chats};

const PAUSE: Duration = Duration::from_millis(30);
const MOST_CHATS: usize = 200;
const STOPPED: &str = "Stopped";

#[derive(Default)]
pub struct Conversation {
    pub turns: RefCell<Vec<Turn>>,
    pub changed: Cell<i64>,
    answering: RefCell<Option<Task<()>>>,
    is_answering: Cell<bool>,
}

impl Conversation {
    fn restore(chat: SavedChat) -> Rc<Self> {
        let conversation =
            Conversation { turns: RefCell::new(chat.turns), changed: Cell::new(chat.changed), ..Default::default() };
        conversation.stop();
        Rc::new(conversation)
    }

    pub fn is_answering(&self) -> bool {
        self.is_answering.get()
    }

    pub fn title(&self) -> String {
        let turns = self.turns.borrow();
        turns.first().and_then(|turn| turn.question.lines().next()).unwrap_or_default().to_string()
    }

    pub fn text(&self) -> String {
        let turns = self.turns.borrow();
        turns.iter().map(|turn| format!("{}\n\n{}", turn.question, turn.answer)).collect::<Vec<_>>().join("\n\n\n")
    }

    pub fn stop(&self) {
        *self.answering.borrow_mut() = None;
        self.is_answering.set(false);
        if let Some(turn) = self.turns.borrow_mut().last_mut().filter(|turn| turn.answer.is_empty()) {
            turn.has_failed = true;
            turn.answer = STOPPED.to_string();
        }
    }

    pub fn listen(
        self: &Rc<Self>,
        pieces: Receiver<Piece>,
        cx: &mut Context<Launcher>,
        on_news: impl Fn() + 'static,
        on_end: impl Fn() + 'static,
    ) {
        self.is_answering.set(true);
        let conversation = self.clone();
        *self.answering.borrow_mut() = Some(cx.spawn(async move |launcher, cx| {
            let mut is_done = false;
            while !is_done {
                cx.background_executor().timer(PAUSE).await;
                let mut has_news = false;
                is_done = loop {
                    match pieces.try_recv() {
                        Ok(piece) => conversation.add(&piece),
                        Err(error) => break error == TryRecvError::Disconnected,
                    }
                    has_news = true;
                };
                if is_done {
                    conversation.is_answering.set(false);
                    on_end();
                }
                if has_news || is_done {
                    on_news();
                    let _ = launcher.update(cx, |_, cx| cx.notify());
                }
            }
        }));
    }

    fn add(&self, piece: &Piece) {
        let mut turns = self.turns.borrow_mut();
        let Some(turn) = turns.last_mut() else { return };
        match piece {
            Piece::Text(text) => turn.answer.push_str(text),
            Piece::Error(error) => {
                turn.has_failed = true;
                turn.answer = format!("{}\n\nError: {error}", turn.answer).trim_start().to_string();
            }
        }
    }
}

pub struct Conversations(RefCell<Vec<Rc<Conversation>>>);

impl Conversations {
    pub fn load() -> Self {
        Conversations(RefCell::new(load_chats().into_iter().map(Conversation::restore).collect()))
    }

    pub fn all(&self) -> Vec<Rc<Conversation>> {
        self.0.borrow().clone()
    }

    pub fn latest(&self) -> Option<Rc<Conversation>> {
        self.0.borrow().first().cloned()
    }

    pub fn get(&self, id: &str) -> Option<Rc<Conversation>> {
        self.0.borrow().iter().find(|chat| chat.changed.get().to_string() == id).cloned()
    }

    pub fn put_first(&self, conversation: &Rc<Conversation>) {
        let mut chats = self.0.borrow_mut();
        let newest = chats.iter().map(|chat| chat.changed.get()).max().unwrap_or_default();
        conversation.changed.set(chrono::Utc::now().timestamp_millis().max(newest + 1));
        chats.retain(|chat| !Rc::ptr_eq(chat, conversation));
        chats.insert(0, conversation.clone());
        chats.iter().skip(MOST_CHATS).for_each(|chat| chat.stop());
        chats.truncate(MOST_CHATS);
    }

    pub fn remove(&self, conversation: &Rc<Conversation>) {
        conversation.stop();
        self.0.borrow_mut().retain(|chat| !Rc::ptr_eq(chat, conversation));
        self.save();
    }

    pub fn clear(&self) {
        self.0.borrow_mut().drain(..).for_each(|chat| chat.stop());
        self.save();
    }

    pub fn save(&self) {
        let chats = self.0.borrow();
        let saved =
            chats.iter().map(|chat| SavedChat { changed: chat.changed.get(), turns: chat.turns.borrow().clone() });
        save_chats(&saved.collect::<Vec<_>>());
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::{Conversation, Conversations, Piece};
    use crate::storage::{SavedChat, Turn};

    fn chat(question: &str, answer: &str) -> Rc<Conversation> {
        let turn = Turn { question: question.into(), answer: answer.into(), has_failed: false };
        Conversation::restore(SavedChat { changed: 1, turns: vec![turn] })
    }

    #[test]
    fn marks_answers_that_never_came() {
        assert!(chat("a", "").turns.borrow()[0].has_failed);
        assert!(!chat("a", "b").turns.borrow()[0].has_failed);
    }

    #[test]
    fn collects_the_pieces_of_an_answer() {
        let chat = chat("a\nb", "On");
        chat.add(&Piece::Text("e".into()));
        chat.add(&Piece::Error("lost".into()));
        assert_eq!((chat.title().as_str(), chat.text().as_str()), ("a", "a\nb\n\nOne\n\nError: lost"));
    }

    #[test]
    fn puts_the_last_used_chat_first() {
        let (old, new) = (chat("old", "x"), chat("new", "y"));
        let chats = Conversations(RefCell::default());
        [&old, &new, &old].into_iter().for_each(|chat| chats.put_first(chat));
        assert_eq!(chats.all().len(), 2);
        assert_eq!(chats.latest().unwrap().title(), "old");
        assert_eq!(chats.get(&new.changed.get().to_string()).unwrap().title(), "new");
    }
}
