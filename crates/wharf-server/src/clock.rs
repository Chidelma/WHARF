use std::time::{SystemTime, UNIX_EPOCH};

pub struct Clock;

impl Clock {
    pub fn now_seconds() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|age| age.as_secs())
            .unwrap_or_default()
    }
}
