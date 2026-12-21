use wharf_service::ServiceError;

use crate::{BrowseError, RemoteProblem};

pub struct MirrorProblem;

impl MirrorProblem {
    pub fn of(error: ServiceError) -> BrowseError {
        Self::convert(error)
    }

    fn convert(error: ServiceError) -> BrowseError {
        match error {
            ServiceError::UnknownPair(_) => BrowseError::NotFound,
            ServiceError::Connection(remote) => {
                BrowseError::Remote(RemoteProblem::sentence(&remote))
            }
            other => BrowseError::BadSetting(other.to_string()),
        }
    }
}
