use std::path::PathBuf;

use crate::pair_command::PairCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wake {
    Sync(bool),
    Restore(PathBuf, String),
    UseDrive,
    Stop,
}

impl Wake {
    pub fn from_command(command: Option<PairCommand>) -> Self {
        match command {
            Some(PairCommand::SyncNow) => Self::Sync(false),
            Some(PairCommand::AllowDeletes) => Self::Sync(true),
            Some(PairCommand::UseDrive) => Self::UseDrive,
            Some(PairCommand::Restore(drive, drive_id)) => Self::Restore(drive, drive_id),
            Some(PairCommand::Stop) | None => Self::Stop,
        }
    }
}
