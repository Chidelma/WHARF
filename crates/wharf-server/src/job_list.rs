use serde::Serialize;

use crate::JobView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobList {
    pub jobs: Vec<JobView>,
}
