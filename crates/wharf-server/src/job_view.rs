use serde::Serialize;

use crate::JobState;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct JobView {
    pub id: u64,
    pub title: String,
    pub state: JobState,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub message: String,
}
