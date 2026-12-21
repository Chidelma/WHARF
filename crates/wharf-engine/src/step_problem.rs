use std::io;

use wharf_local::ScanError;
use wharf_s3::RemoteError;

pub enum StepProblem {
    Changed,
    Failed(String),
}

impl From<io::Error> for StepProblem {
    fn from(error: io::Error) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<ScanError> for StepProblem {
    fn from(error: ScanError) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<RemoteError> for StepProblem {
    fn from(error: RemoteError) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<tokio::task::JoinError> for StepProblem {
    fn from(error: tokio::task::JoinError) -> Self {
        Self::Failed(error.to_string())
    }
}
