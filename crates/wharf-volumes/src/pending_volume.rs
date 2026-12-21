use std::sync::mpsc::Receiver;
use std::time::Instant;

use crate::{MountEntry, SpaceReader, Volume, VolumeSpace};

pub struct PendingVolume {
    entry: MountEntry,
    space: Receiver<Option<VolumeSpace>>,
}

impl PendingVolume {
    pub fn start(entry: MountEntry) -> Self {
        let space = SpaceReader::start(&entry.path);
        Self { entry, space }
    }

    pub fn finish(self, deadline: Instant) -> Volume {
        let wait = deadline.saturating_duration_since(Instant::now());
        let space = self.space.recv_timeout(wait).ok().flatten();
        Volume {
            name: self.entry.name,
            path: self.entry.path,
            space,
        }
    }
}
