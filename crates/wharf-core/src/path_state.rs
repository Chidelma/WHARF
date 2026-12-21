use crate::{Change, LocalFile, RemoteObject, SyncedFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathState {
    pub local: Option<LocalFile>,
    pub synced: Option<SyncedFile>,
    pub remote: Option<RemoteObject>,
}

impl PathState {
    pub fn new(
        local: Option<LocalFile>,
        synced: Option<SyncedFile>,
        remote: Option<RemoteObject>,
    ) -> Self {
        Self {
            local,
            synced,
            remote,
        }
    }

    pub fn local_change(&self) -> Change {
        let before = self.synced.as_ref().map(|synced| &synced.local);
        Change::between(before, self.local.as_ref())
    }

    pub fn remote_change(&self) -> Change {
        let before = self.synced.as_ref().map(|synced| &synced.remote);
        Change::between(before, self.remote.as_ref())
    }
}
