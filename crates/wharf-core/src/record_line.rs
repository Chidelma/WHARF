use serde::{Deserialize, Serialize};

use crate::{LocalFile, PathError, RelativePath, RemoteObject, SyncedFile};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordLine {
    pub path: String,
    pub local_size: u64,
    pub local_modified_millis: i64,
    pub remote_size: u64,
    pub etag: String,
}

impl RecordLine {
    pub fn from_entry((path, file): (&RelativePath, &SyncedFile)) -> Self {
        Self {
            path: path.as_str().to_string(),
            local_size: file.local.size,
            local_modified_millis: file.local.modified_millis,
            remote_size: file.remote.size,
            etag: file.remote.etag.clone(),
        }
    }

    pub fn into_entry(self) -> Result<(RelativePath, SyncedFile), PathError> {
        let path = RelativePath::parse(&self.path)?;
        let local = LocalFile::new(self.local_size, self.local_modified_millis);
        let remote = RemoteObject::new(self.remote_size, &self.etag);
        Ok((path, SyncedFile::new(local, remote)))
    }
}
