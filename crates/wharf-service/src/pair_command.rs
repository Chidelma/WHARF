use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairCommand {
    SyncNow,
    AllowDeletes,
    UseDrive,
    Restore(PathBuf, String),
    Stop,
}
