use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveMarker {
    file: PathBuf,
    id: String,
}

impl DriveMarker {
    pub const FILE_NAME: &'static str = ".wharf-drive";

    pub fn new(drive: &Path, id: &str) -> Self {
        Self {
            file: drive.join(Self::FILE_NAME),
            id: id.to_string(),
        }
    }

    pub fn read(drive: &Path) -> Option<String> {
        let text = fs::read_to_string(drive.join(Self::FILE_NAME)).ok()?;
        Self::id_in(text.trim())
    }

    fn id_in(text: &str) -> Option<String> {
        if text.is_empty() {
            return None;
        }
        Some(text.to_string())
    }

    pub fn write(&self) -> io::Result<()> {
        fs::write(&self.file, format!("{}\n", self.id))
    }

    pub fn present(&self) -> bool {
        fs::read_to_string(&self.file).is_ok_and(|text| text.trim() == self.id)
    }
}
