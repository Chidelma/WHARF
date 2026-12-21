use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

use crate::{ArchiveError, ArchiveIndex};

#[derive(Default)]
pub struct IndexCache {
    kept: Mutex<VecDeque<(Stamp, Arc<ArchiveIndex>)>>,
}

type Stamp = (PathBuf, u64, Option<SystemTime>);

impl IndexCache {
    const MOST_KEPT: usize = 8;

    pub fn get(
        &self,
        path: &Path,
        read: impl FnOnce() -> Result<ArchiveIndex, ArchiveError>,
    ) -> Result<Arc<ArchiveIndex>, ArchiveError> {
        let stamp = Self::stamp_of(path)?;
        match self.kept_index(&stamp) {
            Some(index) => Ok(index),
            None => self.keep(stamp, read()?),
        }
    }

    fn stamp_of(path: &Path) -> Result<Stamp, ArchiveError> {
        let metadata = path.metadata()?;
        Ok((path.to_path_buf(), metadata.len(), metadata.modified().ok()))
    }

    fn kept_index(&self, stamp: &Stamp) -> Option<Arc<ArchiveIndex>> {
        self.lock()
            .iter()
            .find(|(kept, _)| kept == stamp)
            .map(|(_, index)| Arc::clone(index))
    }

    fn keep(&self, stamp: Stamp, index: ArchiveIndex) -> Result<Arc<ArchiveIndex>, ArchiveError> {
        let shared = Arc::new(index);
        let mut kept = self.lock();
        kept.retain(|(other, _)| other.0 != stamp.0);
        kept.push_front((stamp, Arc::clone(&shared)));
        kept.truncate(Self::MOST_KEPT);
        Ok(shared)
    }

    fn lock(&self) -> MutexGuard<'_, VecDeque<(Stamp, Arc<ArchiveIndex>)>> {
        self.kept
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
