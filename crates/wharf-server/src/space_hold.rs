use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use crate::SpaceBook;

pub struct SpaceHold {
    book: Arc<SpaceBook>,
    pub vault: PathBuf,
    pub bytes: u64,
    pub kept: bool,
    pub started: Instant,
}

impl SpaceHold {
    pub fn new(book: Arc<SpaceBook>, vault: &Path, bytes: u64) -> Self {
        Self {
            book,
            vault: vault.to_path_buf(),
            bytes,
            kept: false,
            started: Instant::now(),
        }
    }

    pub fn keep(mut self) {
        self.kept = true;
    }
}

impl Drop for SpaceHold {
    fn drop(&mut self) {
        self.book.release(self);
    }
}
