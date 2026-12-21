use std::path::PathBuf;

use crate::{PutDetails, S3Key};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyJob {
    pub source: PathBuf,
    pub key: S3Key,
    pub replace: bool,
    pub details: PutDetails,
}
