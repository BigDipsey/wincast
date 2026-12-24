use std::path::Path;
use std::time::Duration;

use gpui_kit::*;

use super::Files;
use super::reader::{Content, FileInfo};
use crate::core::{Item, Launcher, Page, Preview, Ranking, Shared, shared};
use crate::platform::load_thumbnail;
use crate::storage::Usage;

pub const NAME: &str = "Files";

const PAUSE: Duration = Duration::from_millis(120);

pub struct FilesPage {
    files: Files,
    usage: Shared<Usage>,
    shown: Shared<Option<FileInfo>>,
    loading: Shared<Option<Task<()>>>,
}

impl FilesPage {
    pub fn new(files: Files, usage: Shared<Usage>) -> Self {
        FilesPage { files, usage, shown: shared(None), loading: shared(None) }
    }

    fn show(&self, path: &Path, cx: &mut Context<Launcher>) {
        if self.shown.borrow().as_ref().is_some_and(|file| file.path == path) {
            return;
        }
        self.leave(cx);
        let file = FileInfo::read(path);
        let is_loading = matches!(file.content, Content::Loading);
        *self.shown.borrow_mut() = Some(file);
        if is_loading {
            *self.loading.borrow_mut() = Some(self.load_picture(path, cx));
        }
    }

    fn load_picture(&self, path: &Path, cx: &mut Context<Launcher>) -> Task<()> {
        let (shown, path) = (self.shown.clone(), path.to_path_buf());
        cx.spawn(async move |launcher, cx| {
            cx.background_executor().timer(PAUSE).await;
            let thumbnail = load_thumbnail(path).await;
            if let Some(file) = shown.borrow_mut().as_mut() {
                file.finish(thumbnail);
            }
            let _ = launcher.update(cx, |_, cx| cx.notify());
        })
    }
}

impl Page for FilesPage {
    fn name(&self) -> &'static str {
        NAME
    }

    fn prefix(&self) -> Option<&'static str> {
        Some("f ")
    }

    fn placeholder(&self) -> &'static str {
        "Search files..."
    }

    fn empty_text(&self, query: &str) -> &'static str {
        if query.is_empty() { "Type to search your files" } else { "No results" }
    }

    fn find(&self, query: &str, _: &mut Context<Launcher>) -> Vec<Item> {
        let usage = self.usage.borrow();
        let mut ranking = Ranking::new(query, &usage);
        self.files.borrow().iter().for_each(|file| ranking.offer(file, 0));
        ranking.finish()
    }

    fn preview(&self, item: &Item, cx: &mut Context<Launcher>) -> Option<Preview> {
        self.show(&item.path, cx);
        self.shown.borrow().as_ref().map(|file| file.preview(item))
    }

    fn leave(&self, cx: &mut Context<Launcher>) {
        *self.loading.borrow_mut() = None;
        let old = self.shown.borrow_mut().take();
        if let Some(Content::Picture(path)) = old.map(|file| file.content) {
            ImageSource::from(path).remove_asset(cx);
        }
    }
}
