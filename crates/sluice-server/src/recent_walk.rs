use std::cmp::Reverse;
use std::fs::{self, DirEntry};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sluice_core::SparseBundle;
use sluice_files::ItemName;

use crate::{CrossNames, FolderReader, ItemKind, ItemView, RecentFile, WalkStart};

pub struct RecentWalk {
    files: Vec<RecentFile>,
    scanned: u64,
    started: Instant,
}

impl RecentWalk {
    const MOST_FILES: usize = 50;
    const MOST_WAITING: usize = 2_000;
    const MOST_SCANNED: u64 = 200_000;
    const MOST_TIME: Duration = Duration::from_secs(5);

    pub fn newest(starts: Vec<(WalkStart, String, &str)>) -> Vec<RecentFile> {
        let mut walk = Self {
            files: Vec::new(),
            scanned: 0,
            started: Instant::now(),
        };
        starts
            .into_iter()
            .for_each(|(start, drive, place)| walk.read_place(start, &drive, place));
        walk.keep_newest();
        walk.files
    }

    fn read_place(&mut self, start: WalkStart, drive: &str, place: &str) {
        let own = |folder: &str, item: ItemView| RecentFile {
            drive: drive.to_string(),
            place: place.to_string(),
            folder: folder.to_string(),
            item,
        };
        self.files
            .extend(start.files.into_iter().map(|item| own("", item)));
        let mut folders = start.folders;
        while let Some((folder, relative)) = folders.pop() {
            folders.extend(self.read_folder(&own, &folder, &relative));
        }
    }

    fn read_folder(
        &mut self,
        own: &dyn Fn(&str, ItemView) -> RecentFile,
        folder: &Path,
        relative: &str,
    ) -> Vec<(PathBuf, String)> {
        let entries = self.entries_of(folder);
        let files = entries
            .iter()
            .filter_map(Self::file_of)
            .map(|item| own(relative, item));
        self.files.extend(files);
        self.prune();
        entries
            .iter()
            .filter_map(|entry| Self::folder_of(entry, relative))
            .collect()
    }

    fn entries_of(&mut self, folder: &Path) -> Vec<DirEntry> {
        let left = match self.started.elapsed() < Self::MOST_TIME {
            true => Self::MOST_SCANNED.saturating_sub(self.scanned),
            false => 0,
        };
        let entries: Vec<DirEntry> = fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| !Self::is_hidden(entry))
            .take(usize::try_from(left).unwrap_or(usize::MAX))
            .collect();
        self.scanned += entries.len() as u64;
        entries
    }

    fn is_hidden(entry: &DirEntry) -> bool {
        let name = entry.file_name().to_string_lossy().into_owned();
        name.starts_with('.') || ItemName::is_own(&name)
    }

    fn file_of(entry: &DirEntry) -> Option<ItemView> {
        let name = entry.file_name().to_string_lossy().into_owned();
        let item = FolderReader::view(name, &entry.metadata().ok()?)?;
        (item.kind == ItemKind::File).then_some(item)
    }

    fn folder_of(entry: &DirEntry, relative: &str) -> Option<(PathBuf, String)> {
        let real_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        let name = entry.file_name().to_string_lossy().into_owned();
        (real_folder && !SparseBundle::is_bundle(&entry.path()))
            .then(|| (entry.path(), CrossNames::join(relative, &name)))
    }

    fn prune(&mut self) {
        if self.files.len() > Self::MOST_WAITING {
            self.keep_newest();
        }
    }

    fn keep_newest(&mut self) {
        self.files
            .sort_by_key(|file| Reverse(file.item.modified_seconds));
        self.files.truncate(Self::MOST_FILES);
    }
}
