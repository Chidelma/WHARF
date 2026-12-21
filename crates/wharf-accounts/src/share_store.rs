use std::path::PathBuf;

use crate::{AccountError, KeptBook, ShareBook};

#[derive(Default)]
pub struct ShareStore {
    kept: KeptBook<ShareBook>,
}

impl ShareStore {
    pub fn open(path: PathBuf) -> std::io::Result<Self> {
        Ok(Self {
            kept: KeptBook::open(path)?,
        })
    }

    pub fn book(&self) -> ShareBook {
        self.kept.book()
    }

    pub fn change(&self, change: impl FnOnce(&mut ShareBook)) -> Result<(), AccountError> {
        self.kept.change(|book| {
            change(book);
            Ok(())
        })
    }
}
