use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use sluice_core::AtomicFile;

use crate::ObjectRecord;

pub struct NoteShelf {
    root: PathBuf,
}

impl NoteShelf {
    const FOLDER: [&'static str; 2] = [".sluice", "notes"];
    const GROUP_LETTERS: usize = 2;

    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    pub fn read(&self, path: &Path) -> Option<ObjectRecord> {
        serde_json::from_slice(&fs::read(self.place_of(path)).ok()?).ok()
    }

    pub fn write(&self, path: &Path, record: &ObjectRecord) -> io::Result<()> {
        let place = self.place_of(path);
        let text = serde_json::to_string(record).map_err(io::Error::other)?;
        AtomicFile::write(&place, &text)
    }

    pub fn forget(&self, path: &Path) {
        let _ = fs::remove_file(self.place_of(path));
    }

    fn place_of(&self, path: &Path) -> PathBuf {
        let inside = path.strip_prefix(&self.root).unwrap_or(path);
        let name = hex::encode(Sha256::digest(inside.to_string_lossy().as_bytes()));
        Self::FOLDER
            .iter()
            .fold(self.root.clone(), |folder, part| folder.join(part))
            .join(&name[..Self::GROUP_LETTERS])
            .join(name)
    }
}
