use std::fs::{self, DirEntry};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::Sender;
use wharf_core::SparseBundle;
use wharf_files::ItemName;

use crate::{FolderReader, ItemView, PrivateFolders, SearchFilter, SearchHit, WalkStart};

pub struct SearchWalk {
    filter: SearchFilter,
    query: String,
    sender: Sender<SearchHit>,
    stack: Vec<(PathBuf, String)>,
    files: Vec<ItemView>,
    private: PrivateFolders,
    scanned: u64,
    hits: usize,
    started: Instant,
    reported: Instant,
}

impl SearchWalk {
    const MOST_HITS: usize = 1_000;
    const MOST_SCANNED: u64 = 500_000;
    const MOST_TIME: Duration = Duration::from_secs(30);
    const REPORT_EVERY: Duration = Duration::from_millis(500);
    const SEPARATOR: &'static str = "/";

    pub fn new(
        filter: SearchFilter,
        query: String,
        start: WalkStart,
        sender: Sender<SearchHit>,
    ) -> Self {
        let now = Instant::now();
        Self {
            filter,
            query,
            sender,
            stack: start.folders,
            files: start.files,
            private: start.private,
            scanned: 0,
            hits: 0,
            started: now,
            reported: now,
        }
    }

    pub fn run(mut self) {
        let finished = self.filter.is_empty() || self.walk();
        let last = self.hit(String::new(), None, true, !finished);
        let _ = self.sender.blocking_send(last);
    }

    fn walk(&mut self) -> bool {
        let files = std::mem::take(&mut self.files);
        files
            .into_iter()
            .all(|file| self.send_match(Some(file), ""))
            && self.walk_folders()
    }

    fn walk_folders(&mut self) -> bool {
        while let Some((folder, relative)) = self.stack.pop() {
            match self.within_limits() && self.read_folder(&folder, &relative) {
                true => continue,
                false => return false,
            }
        }
        true
    }

    fn within_limits(&self) -> bool {
        self.hits < Self::MOST_HITS
            && self.scanned < Self::MOST_SCANNED
            && self.started.elapsed() < Self::MOST_TIME
    }

    fn read_folder(&mut self, folder: &PathBuf, relative: &str) -> bool {
        let Ok(entries) = fs::read_dir(folder) else {
            return true;
        };
        let mut sorted: Vec<DirEntry> = entries
            .flatten()
            .filter(|entry| !self.private.hides(&entry.path()))
            .collect();
        sorted.sort_by_key(|entry| std::cmp::Reverse(entry.file_name()));
        sorted
            .into_iter()
            .all(|entry| self.look_at(entry, relative))
    }

    fn look_at(&mut self, entry: DirEntry, relative: &str) -> bool {
        let name = entry.file_name().to_string_lossy().into_owned();
        self.scanned += 1;
        let keep_going = self.within_limits() && self.report_progress();
        let item = Self::item_of(&entry, &name);
        self.remember_folder(&entry, &name, relative);
        keep_going && self.send_match(item, relative)
    }

    fn item_of(entry: &DirEntry, name: &str) -> Option<ItemView> {
        let own = ItemName::is_own(name);
        let metadata = entry.metadata().ok().filter(|_| !own)?;
        FolderReader::view(name.to_string(), &metadata)
    }

    fn remember_folder(&mut self, entry: &DirEntry, name: &str, relative: &str) {
        let real_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        let hidden = ItemName::is_own(name) || SparseBundle::is_bundle(&entry.path());
        if real_folder && !hidden {
            self.stack
                .push((entry.path(), Self::joined(relative, name)));
        }
    }

    fn send_match(&mut self, item: Option<ItemView>, relative: &str) -> bool {
        match item.filter(|item| self.filter.matches(item)) {
            Some(found) => self.send_found(found, relative),
            None => true,
        }
    }

    fn send_found(&mut self, found: ItemView, relative: &str) -> bool {
        self.hits += 1;
        let hit = self.hit(relative.to_string(), Some(found), false, false);
        self.sender.blocking_send(hit).is_ok()
    }

    fn report_progress(&mut self) -> bool {
        match self.reported.elapsed() >= Self::REPORT_EVERY {
            true => self.send_progress(),
            false => true,
        }
    }

    fn send_progress(&mut self) -> bool {
        self.reported = Instant::now();
        let progress = self.hit(String::new(), None, false, false);
        self.sender.blocking_send(progress).is_ok()
    }

    fn hit(
        &self,
        folder: String,
        item: Option<ItemView>,
        done: bool,
        truncated: bool,
    ) -> SearchHit {
        SearchHit {
            query: self.query.clone(),
            folder,
            item,
            scanned: self.scanned,
            done,
            truncated,
        }
    }

    fn joined(relative: &str, name: &str) -> String {
        match relative.is_empty() {
            true => name.to_string(),
            false => [relative, name].join(Self::SEPARATOR),
        }
    }
}
