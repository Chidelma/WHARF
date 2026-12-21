use thiserror::Error;
use wharf_core::RecordError;
use wharf_local::ScanError;
use wharf_s3::RemoteError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Scan(#[from] ScanError),
    #[error(transparent)]
    Remote(#[from] RemoteError),
    #[error(transparent)]
    Record(#[from] RecordError),
    #[error(
        "Wharf stopped because this pass would remove {count} of {total} synced files from the bucket. Check that the drive and the bucket are the right ones, then allow the deletes. Removed files stay in the deleted area for 30 days."
    )]
    TooManyDeletes { count: usize, total: usize },
    #[error("the sync pass stopped: {0}")]
    Stopped(String),
}
