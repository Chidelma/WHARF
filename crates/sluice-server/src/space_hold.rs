use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::SpaceBook;

pub struct SpaceHold {
    book: Arc<SpaceBook>,
    vault: PathBuf,
    bytes: u64,
    used: u64,
}

impl SpaceHold {
    pub fn new(book: Arc<SpaceBook>, vault: &Path, bytes: u64) -> Self {
        Self {
            book,
            vault: vault.to_path_buf(),
            bytes,
            used: 0,
        }
    }

    pub fn keep(mut self) {
        self.used = self.bytes;
    }
}

impl Drop for SpaceHold {
    fn drop(&mut self) {
        self.book.release(&self.vault, self.bytes, self.used);
    }
}
