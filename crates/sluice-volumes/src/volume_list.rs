use std::time::{Duration, Instant};

use crate::{MountEntry, MountTable, PendingVolume, Volume};

pub struct VolumeList;

impl VolumeList {
    const SPACE_TIME_LIMIT: Duration = Duration::from_secs(2);

    pub fn read() -> Vec<Volume> {
        Self::with_space(MountTable::read())
    }

    pub fn read_machine() -> Vec<Volume> {
        Self::with_space(MountTable::read_machine())
    }

    fn with_space(entries: Vec<MountEntry>) -> Vec<Volume> {
        let pending: Vec<PendingVolume> = entries.into_iter().map(PendingVolume::start).collect();
        let deadline = Instant::now() + Self::SPACE_TIME_LIMIT;
        pending
            .into_iter()
            .map(|volume| volume.finish(deadline))
            .collect()
    }
}
