use wharf_core::{RelativePath, SyncRecord, SyncedFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordEffect {
    Keep,
    Set(SyncedFile),
    Remove,
}

impl RecordEffect {
    pub fn apply(&self, path: &RelativePath, record: &mut SyncRecord) {
        match self {
            Self::Keep => {}
            Self::Set(file) => record.set(path.clone(), file.clone()),
            Self::Remove => record.remove(path),
        }
    }
}
