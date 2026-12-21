use std::fs::Metadata;
use std::time::{SystemTime, UNIX_EPOCH};

use wharf_core::LocalFile;

pub struct FileStamp;

impl FileStamp {
    pub fn of(metadata: &Metadata) -> LocalFile {
        let modified = metadata.modified().unwrap_or(UNIX_EPOCH);
        LocalFile::new(metadata.len(), Self::millis_since_epoch(modified))
    }

    fn millis_since_epoch(time: SystemTime) -> i64 {
        match time.duration_since(UNIX_EPOCH) {
            Ok(after) => i64::try_from(after.as_millis()).unwrap_or(i64::MAX),
            Err(before) => -i64::try_from(before.duration().as_millis()).unwrap_or(i64::MAX),
        }
    }
}
