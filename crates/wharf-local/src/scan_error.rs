use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScanError {
    #[error("could not open the folder {}: {source}", path.display())]
    Root { path: PathBuf, source: io::Error },
    #[error("could not read {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
}

impl ScanError {
    pub fn root(path: &Path, source: io::Error) -> Self {
        Self::Root {
            path: path.to_path_buf(),
            source,
        }
    }

    pub fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }
}
