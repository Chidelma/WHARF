use wharf_s3::RemoteError;

use crate::{ConnectedBucket, ProfileProblem, RemoteProblem};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountListing {
    pub buckets: Vec<ConnectedBucket>,
    pub problems: Vec<ProfileProblem>,
}

impl AccountListing {
    pub fn add(&mut self, profile: &str, found: Result<Vec<ConnectedBucket>, RemoteError>) {
        match found {
            Ok(buckets) => self.buckets.extend(buckets),
            Err(error) => self.problems.push(ProfileProblem {
                profile: profile.to_string(),
                message: RemoteProblem::sentence(&error),
            }),
        }
    }
}
