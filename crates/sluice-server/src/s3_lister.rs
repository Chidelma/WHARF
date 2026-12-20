use std::fs::{self, DirEntry};
use std::path::Path;
use std::time::SystemTime;

use sluice_files::ItemName;

use crate::{DriveFolder, ObjectNotes, S3Entry, S3Etag, S3Listing};

pub struct S3Lister<'a> {
    pub root: &'a Path,
    pub notes: &'a ObjectNotes,
    pub prefix: &'a str,
    pub rolled: bool,
    pub after: &'a str,
    pub most: usize,
}

struct Found {
    sort_key: String,
    entry: DirEntry,
    folder: bool,
}

impl S3Lister<'_> {
    const SEPARATOR: char = '/';

    pub fn list(&self) -> S3Listing {
        let (base, start) = self.split_prefix();
        let mut entries = Vec::new();
        let folder = self.base_folder(base);
        if let Some(folder) = folder {
            self.visit(&folder, base, start, &mut entries);
        }
        let truncated = entries.len() > self.most;
        entries.truncate(self.most);
        S3Listing { entries, truncated }
    }

    fn split_prefix(&self) -> (&str, &str) {
        match self.prefix.rfind(Self::SEPARATOR) {
            Some(index) => self.prefix.split_at(index + 1),
            None => ("", self.prefix),
        }
    }

    fn base_folder(&self, base: &str) -> Option<std::path::PathBuf> {
        let own = base
            .split(Self::SEPARATOR)
            .any(ItemName::is_hidden_from_apps);
        let path = base.trim_end_matches(Self::SEPARATOR);
        DriveFolder::resolve(self.root, path).ok().filter(|_| !own)
    }

    fn visit(
        &self,
        folder: &Path,
        key_base: &str,
        name_start: &str,
        out: &mut Vec<S3Entry>,
    ) -> bool {
        Self::sorted(folder)
            .into_iter()
            .filter(|found| found.sort_key.starts_with(name_start))
            .all(|found| self.take(found, key_base, out))
    }

    fn take(&self, found: Found, key_base: &str, out: &mut Vec<S3Entry>) -> bool {
        let key = format!("{key_base}{}", found.sort_key);
        match (found.folder, self.rolled) {
            (true, true) => self.push_when_after(S3Entry::Prefix(key.clone()), &key, out),
            (true, false) => self.descend(&found.entry.path(), &key, out),
            (false, _) => self.push_object(&found.entry, key, out),
        }
        out.len() <= self.most
    }

    fn descend(&self, folder: &Path, key: &str, out: &mut Vec<S3Entry>) {
        let passed = self.after >= key && !self.after.starts_with(key);
        if !passed {
            self.visit(folder, key, "", out);
        }
    }

    fn push_object(&self, entry: &DirEntry, key: String, out: &mut Vec<S3Entry>) {
        let Ok(metadata) = entry.metadata() else {
            return;
        };
        let object = S3Entry::Object {
            size: metadata.len(),
            modified: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            etag: S3Etag::of(self.notes, &entry.path(), &metadata),
            key: key.clone(),
        };
        self.push_when_after(object, &key, out);
    }

    fn push_when_after(&self, entry: S3Entry, key: &str, out: &mut Vec<S3Entry>) {
        if key > self.after {
            out.push(entry);
        }
    }

    fn sorted(folder: &Path) -> Vec<Found> {
        let mut found: Vec<Found> = fs::read_dir(folder)
            .map(|entries| entries.flatten().filter_map(Self::found_of).collect())
            .unwrap_or_default();
        found.sort_by(|left, right| left.sort_key.cmp(&right.sort_key));
        found
    }

    fn found_of(entry: DirEntry) -> Option<Found> {
        let name = entry.file_name().into_string().ok()?;
        let kind = entry.file_type().ok()?;
        let wanted = !ItemName::is_hidden_from_apps(&name) && (kind.is_dir() || kind.is_file());
        wanted.then(|| Found {
            sort_key: Self::sort_key(name, kind.is_dir()),
            folder: kind.is_dir(),
            entry,
        })
    }

    fn sort_key(name: String, folder: bool) -> String {
        match folder {
            true => format!("{name}{}", Self::SEPARATOR),
            false => name,
        }
    }
}
