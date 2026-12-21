use std::collections::BTreeMap;

use crate::{ArchiveError, InnerPath, TreeEntry};

#[derive(Debug, Default)]
pub struct ArchiveIndex {
    entries: BTreeMap<String, (TreeEntry, usize)>,
    folders: BTreeMap<String, Vec<String>>,
}

impl ArchiveIndex {
    const MOST_ENTRIES: usize = 500_000;

    pub fn add(
        &mut self,
        path: &str,
        entry: TreeEntry,
        position: usize,
    ) -> Result<(), ArchiveError> {
        self.check_room()?;
        self.add_clean(InnerPath::clean(path), entry, position);
        Ok(())
    }

    pub fn list(&self, folder: &str) -> Result<Vec<TreeEntry>, ArchiveError> {
        self.check_folder(folder)?;
        let names = self.folders.get(folder).map_or(&[][..], Vec::as_slice);
        Ok(names
            .iter()
            .filter_map(|path| self.entries.get(path))
            .map(|(entry, _)| entry.clone())
            .collect())
    }

    pub fn find(&self, path: &str) -> Result<TreeEntry, ArchiveError> {
        match path.is_empty() {
            true => Ok(Self::folder_entry("")),
            false => self.found(path).map(|(entry, _)| entry.clone()),
        }
    }

    pub fn position(&self, path: &str) -> Result<usize, ArchiveError> {
        let (entry, position) = self.found(path)?;
        match entry.folder {
            true => Err(ArchiveError::NotAFile),
            false => Ok(*position),
        }
    }

    fn check_room(&self) -> Result<(), ArchiveError> {
        match self.entries.len() < Self::MOST_ENTRIES {
            true => Ok(()),
            false => Err(ArchiveError::TooMany),
        }
    }

    fn check_folder(&self, folder: &str) -> Result<(), ArchiveError> {
        match self.find(folder)?.folder {
            true => Ok(()),
            false => Err(ArchiveError::NotAFolder),
        }
    }

    fn found(&self, path: &str) -> Result<&(TreeEntry, usize), ArchiveError> {
        self.entries.get(path).ok_or(ArchiveError::NotFound)
    }

    fn add_clean(&mut self, path: Option<String>, entry: TreeEntry, position: usize) {
        if let Some(path) = path {
            self.add_parents(&path);
            self.place(&path, entry, position);
        }
    }

    fn add_parents(&mut self, path: &str) {
        let ends: Vec<usize> = path.match_indices('/').map(|(end, _)| end).collect();
        ends.into_iter()
            .for_each(|end| self.add_folder_once(&path[..end]));
    }

    fn add_folder_once(&mut self, path: &str) {
        let known = self
            .entries
            .get(path)
            .is_some_and(|(entry, _)| entry.folder);
        if !known {
            self.place(path, Self::folder_entry(path), 0);
        }
    }

    fn place(&mut self, path: &str, entry: TreeEntry, position: usize) {
        let (parent, name) = InnerPath::parent_and_name(path);
        let named = TreeEntry {
            name: name.to_string(),
            ..entry
        };
        let replaced = self.entries.insert(path.to_string(), (named, position));
        self.remember_child(replaced.is_none(), parent, path);
    }

    fn remember_child(&mut self, new: bool, parent: &str, path: &str) {
        if new {
            self.folders
                .entry(parent.to_string())
                .or_default()
                .push(path.to_string());
        }
    }

    fn folder_entry(path: &str) -> TreeEntry {
        TreeEntry {
            name: InnerPath::parent_and_name(path).1.to_string(),
            folder: true,
            size_bytes: 0,
            modified_seconds: None,
        }
    }
}
