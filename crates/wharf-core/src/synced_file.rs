use crate::{LocalFile, RemoteObject};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncedFile {
    pub local: LocalFile,
    pub remote: RemoteObject,
}

impl SyncedFile {
    pub fn new(local: LocalFile, remote: RemoteObject) -> Self {
        Self { local, remote }
    }
}
