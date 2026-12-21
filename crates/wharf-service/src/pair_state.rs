#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairState {
    Starting,
    Syncing,
    Restoring { done: u64, total: u64 },
    Idle,
    Paused,
    DriveMissing,
    DriveUnconfirmed(String),
    NeedsApproval(String),
    Failed(String),
}
