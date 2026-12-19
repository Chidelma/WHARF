use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::AccountError;

#[derive(Default)]
pub struct AttemptLimit {
    misses: Mutex<HashMap<String, (u32, u64)>>,
}

impl AttemptLimit {
    const MOST_MISSES: u32 = 5;
    const PAUSE_SECONDS: u64 = 60;

    pub fn check(&self, key: &str, now: u64) -> Result<(), AccountError> {
        let mut misses = self.locked();
        misses.retain(|_, (_, last)| now.saturating_sub(*last) < Self::PAUSE_SECONDS);
        let count = misses.get(key).map_or(0, |(count, _)| *count);
        (count < Self::MOST_MISSES)
            .then_some(())
            .ok_or(AccountError::TooManyAttempts)
    }

    pub fn missed(&self, key: &str, now: u64) {
        let mut misses = self.locked();
        let entry = misses.entry(key.to_string()).or_insert((0, now));
        *entry = (entry.0 + 1, now);
    }

    pub fn clear(&self, key: &str) {
        self.locked().remove(key);
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<String, (u32, u64)>> {
        self.misses.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
