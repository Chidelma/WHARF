use std::collections::BTreeMap;

use crate::{LocalFile, PathState, RelativePath, RemoteObject, SyncedFile};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncRecord {
    files: BTreeMap<RelativePath, SyncedFile>,
}

impl SyncRecord {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, path: &RelativePath) -> Option<&SyncedFile> {
        self.files.get(path)
    }

    pub fn set(&mut self, path: RelativePath, file: SyncedFile) {
        self.files.insert(path, file);
    }

    pub fn remove(&mut self, path: &RelativePath) {
        self.files.remove(path);
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn entries(&self) -> impl Iterator<Item = (&RelativePath, &SyncedFile)> {
        self.files.iter()
    }

    pub fn path_state(
        &self,
        path: &RelativePath,
        local: Option<LocalFile>,
        remote: Option<RemoteObject>,
    ) -> PathState {
        PathState::new(local, self.get(path).cloned(), remote)
    }
}

impl FromIterator<(RelativePath, SyncedFile)> for SyncRecord {
    fn from_iter<I: IntoIterator<Item = (RelativePath, SyncedFile)>>(entries: I) -> Self {
        Self {
            files: entries.into_iter().collect(),
        }
    }
}
