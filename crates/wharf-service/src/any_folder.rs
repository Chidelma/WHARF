use std::path::Path;

use crate::{DriveRule, ServiceError};

#[derive(Debug, Default, Clone, Copy)]
pub struct AnyFolder;

impl DriveRule for AnyFolder {
    fn check(&self, _drive: &Path) -> Result<(), ServiceError> {
        Ok(())
    }
}
