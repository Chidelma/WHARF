use std::sync::Mutex;

use sluice_files::{FileError, TransferProgress};

use crate::{JobState, JobView};

pub struct Job {
    pub id: u64,
    pub title: String,
    pub owner: Option<String>,
    pub progress: TransferProgress,
    outcome: Mutex<Option<(JobState, String)>>,
}

impl Job {
    pub fn new(id: u64, owner: Option<String>, title: String) -> Self {
        Self {
            id,
            title,
            owner,
            progress: TransferProgress::default(),
            outcome: Mutex::new(None),
        }
    }

    pub fn finish(&self, result: Result<usize, FileError>) {
        let outcome = Self::outcome_of(result);
        *self
            .outcome
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(outcome);
    }

    pub fn view(&self) -> JobView {
        let (state, message) = self.current();
        JobView {
            id: self.id,
            title: self.title.clone(),
            state,
            done_bytes: self.progress.done_bytes(),
            total_bytes: self.progress.total_bytes(),
            message,
        }
    }

    pub fn is_running(&self) -> bool {
        self.current().0 == JobState::Running
    }

    fn current(&self) -> (JobState, String) {
        let outcome = self
            .outcome
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        outcome
            .clone()
            .unwrap_or((JobState::Running, String::new()))
    }

    fn outcome_of(result: Result<usize, FileError>) -> (JobState, String) {
        match result {
            Ok(_) => (JobState::Done, String::new()),
            Err(FileError::Cancelled) => (JobState::Cancelled, String::new()),
            Err(error) => (JobState::Failed, error.to_string()),
        }
    }
}
