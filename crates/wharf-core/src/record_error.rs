use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::PathError;

#[derive(Debug, Error)]
pub enum RecordError {
    #[error("could not read or write the sync record {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("the sync record file is empty")]
    Empty,
    #[error("the sync record was written by a different version of Wharf")]
    UnknownFormat,
    #[error("a line in the sync record is not valid: {0}")]
    BadLine(#[from] serde_json::Error),
    #[error("the sync record names an unsafe path: {0}")]
    BadPath(#[from] PathError),
}

impl RecordError {
    pub fn io(path: &std::path::Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }
}
