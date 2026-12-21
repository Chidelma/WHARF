use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use crate::{FileError, TransferProgress};

pub struct ProgressFile<'a> {
    file: File,
    progress: &'a TransferProgress,
}

impl<'a> ProgressFile<'a> {
    pub fn create(path: &Path, progress: &'a TransferProgress) -> Result<Self, FileError> {
        Ok(Self {
            file: File::create_new(path)?,
            progress,
        })
    }

    pub fn finish<E>(self, copied: Result<(), E>) -> Result<(), FileError>
    where
        FileError: From<E>,
    {
        self.check_going()?;
        copied?;
        Ok(self.file.sync_all()?)
    }

    fn check_going(&self) -> Result<(), FileError> {
        match self.progress.is_cancelled() {
            true => Err(FileError::Cancelled),
            false => Ok(()),
        }
    }
}

impl Write for ProgressFile<'_> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.check_going().map_err(io::Error::other)?;
        let count = self.file.write(buffer)?;
        self.progress.add_done(count as u64);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
