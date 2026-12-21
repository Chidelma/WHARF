use std::path::Path;

use crate::{FileError, TransferProgress};

pub trait CopySource: Send + Sync {
    fn measure(&self, path: &Path, join: fn(u64, u64) -> u64) -> u64;

    fn size_of(&self, path: &Path) -> u64 {
        self.measure(path, u64::saturating_add)
    }

    fn largest_of(&self, path: &Path) -> u64 {
        self.measure(path, Ord::max)
    }

    fn copy_into(
        &self,
        path: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError>;
}
