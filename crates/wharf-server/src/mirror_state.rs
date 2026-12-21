use wharf_service::PairState;

pub struct MirrorState;

impl MirrorState {
    pub fn kind_of(state: &PairState) -> &'static str {
        Self::kind(state)
    }

    pub fn detail_of(state: &PairState) -> String {
        Self::detail(state)
    }

    pub fn progress_of(state: &PairState) -> (u64, u64) {
        Self::progress(state)
    }

    fn kind(state: &PairState) -> &'static str {
        match state {
            PairState::Starting => "starting",
            PairState::Syncing => "syncing",
            PairState::Restoring { .. } => "restoring",
            PairState::Idle => "idle",
            PairState::Paused => "paused",
            PairState::DriveMissing => "drive_missing",
            PairState::DriveUnconfirmed(_) => "drive_unconfirmed",
            PairState::NeedsApproval(_) => "needs_approval",
            PairState::Failed(_) => "failed",
        }
    }

    fn detail(state: &PairState) -> String {
        match state {
            PairState::DriveUnconfirmed(text)
            | PairState::NeedsApproval(text)
            | PairState::Failed(text) => text.clone(),
            _ => String::new(),
        }
    }

    fn progress(state: &PairState) -> (u64, u64) {
        match state {
            PairState::Restoring { done, total } => (*done, *total),
            _ => (0, 0),
        }
    }
}
