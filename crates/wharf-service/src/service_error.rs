use std::io;

use thiserror::Error;
use wharf_core::PathError;
use wharf_engine::EngineError;
use wharf_s3::RemoteError;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("could not read or write the Wharf settings: {0}")]
    Settings(String),
    #[error("the drive {0} is not connected")]
    MissingDrive(String),
    #[error("the drive {0} is already synced with a bucket")]
    DriveInUse(String),
    #[error("the bucket {0} is already synced with another drive")]
    BucketInUse(String),
    #[error(
        "the bucket {0} already holds files; choose an empty bucket, or the bucket this drive used before"
    )]
    BucketNotEmpty(String),
    #[error("the bucket {0} belongs to another drive; Wharf will not change it")]
    BucketClaimed(String),
    #[error("the drive {0} is not empty; a backup can only be restored to an empty drive")]
    DriveNotEmpty(String),
    #[error(
        "{0} files could not be restored, so the new drive is not used yet; start the restore again. The first one is {1}"
    )]
    RestoreIncomplete(usize, String),
    #[error("Wharf cannot write to the drive {0}; check that it is not read-only")]
    ReadOnlyDrive(String),
    #[error("the bucket settings are not valid: {0}")]
    BadSettings(#[from] PathError),
    #[error("could not reach the bucket: {0}")]
    Connection(#[from] RemoteError),
    #[error(
        "the AWS profile \"{0}\" is not in the server's AWS credentials file; add it, then start the sync again"
    )]
    MissingProfile(String),
    #[error("there is no synced folder with the id {0}")]
    UnknownPair(String),
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("the sync service could not start: {0}")]
    Runtime(#[from] io::Error),
}
