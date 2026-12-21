use crate::{Change, PathState, SyncAction};

pub struct SyncDecision;

impl SyncDecision {
    pub fn decide(state: &PathState) -> SyncAction {
        Self::combine(state.local_change(), state.remote_change())
    }

    fn combine(local: Change, remote: Change) -> SyncAction {
        match (local, remote) {
            (Change::Missing, Change::Missing) | (Change::Unchanged, Change::Unchanged) => {
                SyncAction::Nothing
            }
            (Change::New, Change::New) => SyncAction::CompareContent,
            (Change::Removed, Change::Removed) => SyncAction::ForgetRecord,
            (Change::Missing | Change::Removed, _) => SyncAction::Trash,
            _ => SyncAction::Upload,
        }
    }
}
