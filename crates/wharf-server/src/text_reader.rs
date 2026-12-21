use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::{BrowseError, TextView};

pub struct TextReader;

impl TextReader {
    pub const LIMIT_BYTES: u64 = 256 * 1024;

    pub fn read(file: &Path) -> Result<TextView, BrowseError> {
        let size_bytes = Self::unreadable(file.metadata())?.len();
        let mut bytes = Vec::new();
        let opened = Self::unreadable(File::open(file))?;
        Self::unreadable(opened.take(Self::LIMIT_BYTES).read_to_end(&mut bytes))?;
        Ok(TextView {
            text: String::from_utf8_lossy(&bytes).into_owned(),
            truncated: size_bytes > Self::LIMIT_BYTES,
            size_bytes,
        })
    }

    fn unreadable<T>(result: std::io::Result<T>) -> Result<T, BrowseError> {
        result.map_err(|error| BrowseError::Unreadable(error.to_string()))
    }
}
