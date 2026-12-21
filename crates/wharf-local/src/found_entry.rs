use std::path::PathBuf;

use wharf_core::{LocalFile, RelativePath};

pub enum FoundEntry {
    Ignored,
    Folder(PathBuf, RelativePath),
    File(RelativePath, LocalFile),
}
