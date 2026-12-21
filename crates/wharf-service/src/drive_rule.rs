use std::path::Path;

use crate::ServiceError;

pub trait DriveRule: Send + Sync {
    fn check(&self, drive: &Path) -> Result<(), ServiceError>;
}
