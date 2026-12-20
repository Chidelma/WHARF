use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::{AccountError, PrivateFile, ShareBook};

#[derive(Default)]
pub struct ShareStore {
    path: Option<PathBuf>,
    book: Mutex<ShareBook>,
}

impl ShareStore {
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        let book = PrivateFile::load(&path)?;
        Ok(Self {
            path: Some(path),
            book: Mutex::new(book),
        })
    }

    pub fn book(&self) -> ShareBook {
        self.locked().clone()
    }

    pub fn change(&self, change: impl FnOnce(&mut ShareBook)) -> Result<(), AccountError> {
        let mut book = self.locked();
        let mut next = book.clone();
        change(&mut next);
        self.write_when(next != *book, &next)?;
        *book = next;
        Ok(())
    }

    fn write_when(&self, changed: bool, book: &ShareBook) -> Result<(), AccountError> {
        self.path
            .as_ref()
            .filter(|_| changed)
            .map_or(Ok(()), |path| PrivateFile::save(path, book))
            .map_err(|error| AccountError::NotSaved(error.to_string()))
    }

    fn locked(&self) -> MutexGuard<'_, ShareBook> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
