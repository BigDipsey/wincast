use std::path::{Path, PathBuf};

use crate::core::{Item, Kind, Ranking};
use crate::platform::visit_files;

use super::SETTING;

#[derive(Default)]
pub struct FileIndex {
    folders: Vec<PathBuf>,
    names: String,
    files: Vec<Entry>,
}

struct Entry {
    end: u32,
    folder: u32,
}

impl FileIndex {
    pub fn read(folders: &[PathBuf]) -> Self {
        let mut index = FileIndex::default();
        folders.iter().for_each(|folder| visit_files(folder, &mut |folder, name| index.add(folder, name)));
        index.folders.shrink_to_fit();
        index.names.shrink_to_fit();
        index.files.shrink_to_fit();
        index
    }

    fn add(&mut self, folder: &Path, name: &str) {
        if self.folders.last().is_none_or(|last| last != folder) {
            self.folders.push(folder.to_path_buf());
        }
        self.names.push_str(name);
        self.files.push(Entry { end: self.names.len() as u32, folder: self.folders.len() as u32 - 1 });
    }

    pub fn items(&self) -> impl Iterator<Item = Item> {
        self.entries().map(|(folder, name)| item(folder, name))
    }

    pub fn search(&self, ranking: &mut Ranking, is_wanted: &dyn Fn(&Item) -> bool) {
        for (folder, name) in self.entries() {
            ranking.offer_name(name, || Some(item(folder, name)).filter(is_wanted));
        }
    }

    pub fn find(&self, id: &str) -> Option<Item> {
        let path = Path::new(id);
        let (folder, name) = (path.parent()?, path.file_name()?.to_str()?);
        self.entries().find(|entry| *entry == (folder, name)).map(|(folder, name)| item(folder, name))
    }

    fn entries(&self) -> impl Iterator<Item = (&Path, &str)> {
        let mut start = 0;
        self.files.iter().map(move |file| {
            let end = file.end as usize;
            let name = &self.names[start..end];
            start = end;
            (self.folders[file.folder as usize].as_path(), name)
        })
    }
}

fn item(folder: &Path, name: &str) -> Item {
    Item {
        subtitle: folder.display().to_string(),
        setting: Some(SETTING),
        has_file_icon: true,
        can_have_hotkey: false,
        can_run_as_admin: true,
        ..Item::new(Kind::File, name, folder.join(name))
    }
}

#[cfg(test)]
mod tests {
    use super::FileIndex;
    use crate::core::Ranking;
    use crate::storage::Usage;
    use std::path::Path;

    fn index() -> FileIndex {
        let mut index = FileIndex::default();
        for (folder, name) in [("/a", "Report.pdf"), ("/a", "Übung.txt"), ("/a/b", "report old.pdf"), ("/c", "x")] {
            index.add(Path::new(folder), name);
        }
        index
    }

    #[test]
    fn finds_files_by_their_name() {
        let usage = Usage::default();
        let search = |query: &str| {
            let mut ranking = Ranking::new(query, &usage);
            index().search(&mut ranking, &|_| true);
            ranking.finish().into_iter().map(|item| item.id().replace('\\', "/")).collect::<Vec<_>>()
        };
        assert_eq!(search("report"), ["/a/Report.pdf", "/a/b/report old.pdf"]);
        assert_eq!(search("übung"), ["/a/Übung.txt"]);
        assert!(search("nothing").is_empty());
    }

    #[test]
    fn finds_files_by_their_path() {
        assert_eq!(index().find("/a/b/report old.pdf").unwrap().name, "report old.pdf");
        assert!(index().find("/a/report old.pdf").is_none());
        assert_eq!((index().items().count(), index().folders.len()), (4, 3));
    }
}
