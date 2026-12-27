mod acting;
mod capture;
mod menu;
mod navigation;
mod question;
mod screens;
mod selection;

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

use crate::core::{Features, Item, Layout, Page, Screen, Services};
use crate::platform;
use crate::ui::{Grid, Icons};

pub use menu::Menu;
pub use question::Question;

#[derive(Clone, Copy, PartialEq)]
pub enum Reveal {
    No,
    Jump,
    Up,
    Down,
}

pub struct Launcher {
    pub window: AnyWindowHandle,
    pub services: Services,
    pub features: Features,
    pub search: Entity<InputState>,
    pub page: Rc<dyn Page>,
    pub results: Vec<Item>,
    pub selected: usize,
    pub reveal: Reveal,
    pub scroll: ScrollHandle,
    pub grid: Grid,
    pub icons: Icons,
    pub screen: Option<Rc<dyn Screen>>,
    pub menu: Option<usize>,
    pub menu_kind: Menu,
    pub question: Option<Question>,
    pub notice: Option<String>,
    _subscriptions: Vec<Subscription>,
}

impl Launcher {
    pub fn new(services: Services, mut features: Features, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx));
        search.update(cx, |input, cx| input.focus(window, cx));
        let typing = cx.subscribe_in(&search, window, |this, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => this.typed(window, cx),
            InputEvent::PressEnter { .. } => this.submit(window, cx),
            _ => {}
        });
        let focus = cx.observe_window_activation(window, |this, window, cx| {
            if !platform::is_focused(window) {
                this.hide(window);
                cx.notify();
            }
        });
        let (view, own) = (cx.weak_entity(), window.window_handle());
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == own {
                let _ = view.update(cx, |this, cx| this.intercept(&event.keystroke, window, cx));
            }
        });

        let starts = std::mem::take(&mut features.starts);
        let mut this = Launcher {
            window: own,
            services,
            page: features.pages[0].clone(),
            features,
            search,
            results: Vec::new(),
            selected: 0,
            reveal: Reveal::No,
            scroll: ScrollHandle::new(),
            grid: Grid::new(),
            icons: Icons::default(),
            screen: None,
            menu: None,
            menu_kind: Menu::Item,
            question: None,
            notice: None,
            _subscriptions: vec![typing, focus, keys],
        };
        starts.into_iter().for_each(|start| start(&mut this, cx));
        this.update_placeholder(window, cx);
        this.refresh(cx);
        this
    }

    pub fn query(&self, cx: &App) -> String {
        self.search.read(cx).value().to_string()
    }

    pub fn current(&self) -> Option<&Item> {
        self.results.get(self.selected)
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let query = self.query(cx);
        let page = self.page.clone();
        self.results = page.find(&query, cx);
        if page.layout() == Layout::Grid {
            self.grid.fill(&self.results);
        }
        self.notice = None;
        let missing = self.icons.missing(&self.results);
        self.load_icons(missing, cx);
        self.menu = None;
        self.question = None;
        self.selected = 0;
        self.reveal = Reveal::Up;
        cx.notify();
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        for open in self.features.opens.clone() {
            open(self, cx);
        }
        self.refresh(cx);
    }

    pub fn refresh_from_background(&mut self, cx: &mut Context<Self>) {
        if self.page.follows_background_changes() {
            self.refresh(cx);
        }
    }

    pub fn refresh_and_select(&mut self, wanted: impl Fn(&Item) -> bool, cx: &mut Context<Self>) {
        let old = self.selected;
        self.refresh(cx);
        self.selected = self.results.iter().position(wanted).unwrap_or(old);
        self.reveal = Reveal::No;
    }

    pub fn refresh_current(&mut self, cx: &mut Context<Self>) {
        let (selected, notice) = (self.current().map(|item| item.path.clone()), self.notice.take());
        self.refresh_and_select(|row| Some(&row.path) == selected.as_ref(), cx);
        self.notice = notice;
    }

    pub fn show_news(&mut self, page: &str, cx: &mut Context<Self>) -> bool {
        let is_shown = self.page.name() == page && self.screen.is_none();
        if is_shown && self.menu.is_none() && self.question.is_none() {
            self.refresh_current(cx);
        }
        is_shown && cx.active_window() == Some(self.window)
    }

    pub fn load_icons(&mut self, missing: Vec<PathBuf>, cx: &mut Context<Self>) {
        if missing.is_empty() {
            return;
        }
        let loading = cx.background_executor().spawn(async move { platform::load_icons(missing) });
        cx.spawn(async move |this, cx| {
            let icons = loading.await;
            let _ = this.update(cx, |this, cx| {
                this.icons.add(icons);
                cx.notify();
            });
        })
        .detach();
    }
}
