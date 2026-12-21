use std::sync::{Arc, Mutex, MutexGuard};

use crate::{DrivePlaceSaved, PairSettings, ServiceError, SettingsFile};

#[derive(Clone)]
pub struct PairBook {
    pairs: Arc<Mutex<Vec<PairSettings>>>,
    file: Arc<SettingsFile>,
}

impl PairBook {
    pub fn new(pairs: Vec<PairSettings>, file: SettingsFile) -> Self {
        Self {
            pairs: Arc::new(Mutex::new(pairs)),
            file: Arc::new(file),
        }
    }

    pub fn lock(&self) -> MutexGuard<'_, Vec<PairSettings>> {
        self.pairs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn save(&self, pairs: &[PairSettings]) -> Result<(), ServiceError> {
        self.file.save(pairs)
    }

    pub fn switch_drive(&self, id: &str, place: &DrivePlaceSaved) -> Result<(), ServiceError> {
        let mut pairs = self.lock();
        Self::switch_in(&mut pairs, id, place);
        self.file.save(&pairs)
    }

    fn switch_in(pairs: &mut [PairSettings], id: &str, place: &DrivePlaceSaved) {
        for pair in pairs.iter_mut().filter(|pair| pair.id == id) {
            pair.drive = place.drive.clone();
            pair.drive_id = place.drive_id.clone();
            pair.volume_id = place.volume_id.clone();
        }
    }
}
