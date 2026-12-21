use std::error::Error as StandardError;
use std::io;
use std::path::{Path, PathBuf};

use aws_sdk_s3::error::DisplayErrorContext;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RemoteError {
    #[error("the storage service refused to {action}: {message}")]
    Request {
        action: &'static str,
        message: String,
    },
    #[error("could not read or write {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
    #[error("could not read {} for upload: {message}", path.display())]
    Body { path: PathBuf, message: String },
    #[error("the download of {} stopped early: {written} of {expected} bytes", path.display())]
    ShortDownload {
        path: PathBuf,
        written: u64,
        expected: u64,
    },
    #[error("the storage service did not send {0}")]
    MissingField(&'static str),
}

impl RemoteError {
    pub fn request<E: StandardError>(action: &'static str, error: E) -> Self {
        Self::Request {
            action,
            message: DisplayErrorContext(error).to_string(),
        }
    }

    pub fn io(path: &Path, source: io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }

    pub fn body<E: StandardError>(path: &Path, error: E) -> Self {
        Self::Body {
            path: path.to_path_buf(),
            message: error.to_string(),
        }
    }
}
