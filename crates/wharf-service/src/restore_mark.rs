use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreMark {
    file: PathBuf,
    pair_id: String,
}

impl RestoreMark {
    pub const FILE_NAME: &'static str = ".wharf-restore";

    pub fn new(drive: &Path, pair_id: &str) -> Self {
        Self {
            file: drive.join(Self::FILE_NAME),
            pair_id: pair_id.to_string(),
        }
    }

    pub fn write(&self) -> io::Result<()> {
        fs::write(&self.file, format!("{}\n", self.pair_id))
    }

    pub fn present(&self) -> bool {
        fs::read_to_string(&self.file).is_ok_and(|text| text.trim() == self.pair_id)
    }

    pub fn remove(&self) {
        fs::remove_file(&self.file).ok();
    }
}
