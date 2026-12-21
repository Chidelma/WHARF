use std::fs::{self, DirEntry, FileType};
use std::io;
use std::path::{Path, PathBuf};

use wharf_core::RelativePath;

use crate::file_stamp::FileStamp;
use crate::found_entry::FoundEntry;
use crate::{IgnoreRules, LocalScan, ScanError, SkipReason, SkippedEntry, SystemFlags};

pub struct FolderWalk<'a> {
    rules: &'a IgnoreRules,
    scan: LocalScan,
    pending: Vec<(PathBuf, String)>,
}

impl<'a> FolderWalk<'a> {
    const SEPARATOR: &'static str = "/";

    pub fn run(root: &Path, rules: &'a IgnoreRules) -> Result<LocalScan, ScanError> {
        fs::read_dir(root).map_err(|error| ScanError::root(root, error))?;
        let mut walk = Self {
            rules,
            scan: LocalScan::default(),
            pending: vec![(root.to_path_buf(), String::new())],
        };
        walk.read_pending();
        Ok(walk.scan)
    }

    fn read_pending(&mut self) {
        while let Some((folder, relative)) = self.pending.pop() {
            self.read_folder(&folder, &relative);
        }
    }

    fn read_folder(&mut self, folder: &Path, relative: &str) {
        match fs::read_dir(folder) {
            Ok(entries) => self.read_entries(entries, relative),
            Err(error) => self.skip(SkippedEntry::new(relative, SkipReason::unreadable(&error))),
        }
    }

    fn read_entries(&mut self, entries: fs::ReadDir, relative: &str) {
        for entry in entries {
            let found = self.visit(entry, relative);
            self.record(found);
        }
    }

    fn record(&mut self, found: Result<FoundEntry, SkippedEntry>) {
        match found {
            Ok(FoundEntry::Ignored) => {}
            Ok(FoundEntry::Folder(folder, path)) => {
                self.pending.push((folder, path.as_str().to_string()));
            }
            Ok(FoundEntry::File(path, file)) => {
                self.scan.files.insert(path, file);
            }
            Err(skipped) => self.skip(skipped),
        }
    }

    fn skip(&mut self, skipped: SkippedEntry) {
        self.scan.skipped.push(skipped);
    }

    fn visit(&self, entry: io::Result<DirEntry>, parent: &str) -> Result<FoundEntry, SkippedEntry> {
        let entry =
            entry.map_err(|error| SkippedEntry::new(parent, SkipReason::unreadable(&error)))?;
        let name = Self::unicode_name(&entry, parent)?;
        let text = Self::join(parent, &name);
        Self::unless_ignored(self.ignores(&entry, &name), &entry, &text)
    }

    fn ignores(&self, entry: &DirEntry, name: &str) -> bool {
        self.rules.is_ignored(name)
            || SystemFlags::hidden_from_sync(entry)
            || Self::temporary_file(entry, name)
    }

    fn temporary_file(entry: &DirEntry, name: &str) -> bool {
        IgnoreRules::is_temporary_file_name(name)
            && entry.file_type().is_ok_and(|kind| kind.is_file())
    }

    fn unicode_name(entry: &DirEntry, parent: &str) -> Result<String, SkippedEntry> {
        entry.file_name().into_string().map_err(|raw| {
            SkippedEntry::new(
                &Self::join(parent, &raw.to_string_lossy()),
                SkipReason::NotUnicode,
            )
        })
    }

    fn join(parent: &str, name: &str) -> String {
        [parent, name]
            .iter()
            .filter(|part| !part.is_empty())
            .copied()
            .collect::<Vec<&str>>()
            .join(Self::SEPARATOR)
    }

    fn unless_ignored(
        ignored: bool,
        entry: &DirEntry,
        text: &str,
    ) -> Result<FoundEntry, SkippedEntry> {
        match ignored {
            true => Ok(FoundEntry::Ignored),
            false => Self::kept(entry, text),
        }
    }

    fn kept(entry: &DirEntry, text: &str) -> Result<FoundEntry, SkippedEntry> {
        let path = RelativePath::parse(text)
            .map_err(|_| SkippedEntry::new(text, SkipReason::UnsafeName))?;
        let kind = entry
            .file_type()
            .map_err(|error| SkippedEntry::new(text, SkipReason::unreadable(&error)))?;
        Self::by_kind(entry, path, kind)
    }

    fn by_kind(
        entry: &DirEntry,
        path: RelativePath,
        kind: FileType,
    ) -> Result<FoundEntry, SkippedEntry> {
        match (kind.is_symlink(), kind.is_dir(), kind.is_file()) {
            (true, _, _) => Err(SkippedEntry::new(path.as_str(), SkipReason::Link)),
            (false, true, _) => Ok(FoundEntry::Folder(entry.path(), path)),
            (false, false, true) => Self::file(entry, path),
            (false, false, false) => Err(SkippedEntry::new(path.as_str(), SkipReason::Special)),
        }
    }

    fn file(entry: &DirEntry, path: RelativePath) -> Result<FoundEntry, SkippedEntry> {
        let metadata = entry
            .metadata()
            .map_err(|error| SkippedEntry::new(path.as_str(), SkipReason::unreadable(&error)))?;
        Ok(FoundEntry::File(path, FileStamp::of(&metadata)))
    }
}
