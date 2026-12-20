use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{AccountError, PrivateFile};

#[derive(Default)]
pub struct KeptBook<T> {
    path: Option<PathBuf>,
    book: Mutex<T>,
}

impl<T: Clone + Default + PartialEq + Serialize + DeserializeOwned> KeptBook<T> {
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        let book = PrivateFile::load(&path)?;
        Ok(Self {
            path: Some(path),
            book: Mutex::new(book),
        })
    }

    pub fn book(&self) -> T {
        self.locked().clone()
    }

    pub fn change(
        &self,
        change: impl FnOnce(&mut T) -> Result<(), AccountError>,
    ) -> Result<(), AccountError> {
        let mut book = self.locked();
        let mut next = book.clone();
        change(&mut next)?;
        self.write_when(next != *book, &next)?;
        *book = next;
        Ok(())
    }

    fn write_when(&self, changed: bool, book: &T) -> Result<(), AccountError> {
        self.path
            .as_ref()
            .filter(|_| changed)
            .map_or(Ok(()), |path| PrivateFile::save(path, book))
            .map_err(|error| AccountError::NotSaved(error.to_string()))
    }

    fn locked(&self) -> MutexGuard<'_, T> {
        self.book.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
