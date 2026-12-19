use std::path::Path;

use crate::{FileError, TransferProgress};

pub trait CopySource: Send + Sync {
    fn size_of(&self, path: &Path) -> u64;

    fn copy_into(
        &self,
        path: &Path,
        target: &Path,
        progress: &TransferProgress,
    ) -> Result<(), FileError>;
}
