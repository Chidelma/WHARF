use std::collections::BTreeMap;

use wharf_core::{
    LocalFile, PathState, RelativePath, RemoteObject, SyncAction, SyncDecision, SyncRecord,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedStep {
    pub path: RelativePath,
    pub state: PathState,
    pub action: SyncAction,
}

impl PlannedStep {
    pub fn for_path(
        path: &RelativePath,
        local: &BTreeMap<RelativePath, LocalFile>,
        remote: &BTreeMap<RelativePath, RemoteObject>,
        record: &SyncRecord,
    ) -> Self {
        let state = record.path_state(path, local.get(path).cloned(), remote.get(path).cloned());
        let action = SyncDecision::decide(&state);
        Self {
            path: path.clone(),
            state,
            action,
        }
    }

    pub fn needs_work(&self) -> bool {
        self.action != SyncAction::Nothing
    }

    pub fn trashes(&self) -> bool {
        self.action == SyncAction::Trash
    }
}
