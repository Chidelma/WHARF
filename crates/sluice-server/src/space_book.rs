use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use sluice_files::{CopySource, DiskSource};

use crate::{BrowseError, SizeText, SpaceHold, SpaceUse};

#[derive(Default)]
pub struct SpaceBook {
    vaults: Mutex<HashMap<PathBuf, SpaceUse>>,
}

impl SpaceBook {
    const COUNT_AGAIN_AFTER: Duration = Duration::from_secs(300);

    pub fn used(&self, vault: &Path) -> u64 {
        let known = self.fresh(vault);
        known.unwrap_or_else(|| self.count(vault))
    }

    pub fn hold(
        self: &Arc<Self>,
        vault: &Path,
        bytes: u64,
        limit: u64,
    ) -> Result<SpaceHold, BrowseError> {
        self.used(vault);
        self.reserve(vault, bytes, limit)?;
        Ok(SpaceHold::new(Arc::clone(self), vault, bytes))
    }

    pub fn release(&self, hold: &SpaceHold) {
        if let Some(space) = self.locked().get_mut(&hold.vault) {
            space.held = space.held.saturating_sub(hold.bytes);
            space.used += hold.bytes;
            space.counted_at = space
                .counted_at
                .filter(|time| hold.kept && *time <= hold.started);
        }
    }

    pub fn count_again(&self, vault: &Path) {
        self.count(vault);
    }

    fn fresh(&self, vault: &Path) -> Option<u64> {
        self.locked()
            .get(vault)
            .filter(|space| Self::is_fresh(space))
            .map(|space| space.used)
    }

    fn is_fresh(space: &SpaceUse) -> bool {
        space
            .counted_at
            .is_some_and(|time| time.elapsed() < Self::COUNT_AGAIN_AFTER)
    }

    fn count(&self, vault: &Path) -> u64 {
        let used = DiskSource.size_of(vault);
        let mut vaults = self.locked();
        let held = vaults.get(vault).map_or(0, |space| space.held);
        let space = SpaceUse {
            used,
            held,
            counted_at: Some(Instant::now()),
        };
        vaults.insert(vault.to_path_buf(), space);
        used
    }

    fn reserve(&self, vault: &Path, bytes: u64, limit: u64) -> Result<(), BrowseError> {
        let mut vaults = self.locked();
        let space = vaults.get_mut(vault).ok_or(BrowseError::NotFound)?;
        let wanted = space.used.saturating_add(space.held).saturating_add(bytes);
        Self::check(wanted, space.used, limit)?;
        space.held += bytes;
        Ok(())
    }

    fn check(wanted: u64, used: u64, limit: u64) -> Result<(), BrowseError> {
        match wanted <= limit {
            true => Ok(()),
            false => Err(BrowseError::NoRoom {
                used: SizeText::of(used),
                limit: SizeText::of(limit),
            }),
        }
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<PathBuf, SpaceUse>> {
        self.vaults.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
