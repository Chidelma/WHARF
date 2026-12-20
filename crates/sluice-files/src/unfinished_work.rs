use std::fs::{self, DirEntry, Metadata};
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::{ItemName, PartCopy};

pub struct UnfinishedWork;

impl UnfinishedWork {
    pub const KEEP: Duration = Duration::from_secs(86_400);
    const ID_LENGTH: usize = 32;

    pub fn remove_old(folder: &Path, now: SystemTime) {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        entries.for_each(|entry| Self::visit(&entry, now));
    }

    fn visit(entry: &DirEntry, now: SystemTime) {
        let folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        match (
            Self::is_made_here(&entry.file_name().to_string_lossy()),
            folder,
        ) {
            (true, _) => Self::remove_when_old(&entry.path(), now),
            (false, true) => Self::remove_old(&entry.path(), now),
            (false, false) => {}
        }
    }

    fn is_made_here(name: &str) -> bool {
        let id = name
            .strip_prefix('.')
            .and_then(|rest| rest.split('.').next())
            .unwrap_or_default();
        let letters = id.bytes().all(|letter| letter.is_ascii_hexdigit());
        ItemName::is_work(name) && id.len() == Self::ID_LENGTH && letters
    }

    fn remove_when_old(path: &Path, now: SystemTime) {
        let last = Self::last_change(path).unwrap_or(now);
        let age = now.duration_since(last).unwrap_or_default();
        (age > Self::KEEP).then(|| PartCopy::remove_item(path).ok());
    }

    fn last_change(path: &Path) -> Option<SystemTime> {
        let metadata = fs::symlink_metadata(path).ok()?;
        Self::changes_inside(path, &metadata)
            .into_iter()
            .chain(metadata.modified().ok())
            .max()
    }

    fn changes_inside(path: &Path, metadata: &Metadata) -> Vec<SystemTime> {
        let folder = metadata.is_dir().then(|| fs::read_dir(path).ok()).flatten();
        let entries = folder.into_iter().flatten().flatten();
        entries
            .filter_map(|entry| Self::last_change(&entry.path()))
            .collect()
    }
}
