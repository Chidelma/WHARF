use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::record_text::RecordText;
use crate::{AtomicFile, RecordError, SyncRecord};

#[derive(Debug, Clone)]
pub struct RecordFile {
    path: PathBuf,
}

impl RecordFile {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<SyncRecord, RecordError> {
        let text = self.read_text()?;
        let record = text.as_deref().map(RecordText::parse).transpose()?;
        Ok(record.unwrap_or_default())
    }

    pub fn save(&self, record: &SyncRecord) -> Result<(), RecordError> {
        let text = RecordText::render(record)?;
        AtomicFile::write(&self.path, &text).map_err(|error| RecordError::io(&self.path, error))
    }

    fn read_text(&self) -> Result<Option<String>, RecordError> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(Some(text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(RecordError::io(&self.path, error)),
        }
    }
}
