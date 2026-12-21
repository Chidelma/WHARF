use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

use wharf_engine::{EngineError, PassReport};

use crate::{Activity, PairState, PairStatus, SyncSummary};

#[derive(Clone, Default)]
pub struct StatusBoard {
    statuses: Arc<Mutex<BTreeMap<String, PairStatus>>>,
}

impl StatusBoard {
    pub fn insert(&self, status: PairStatus) {
        self.lock().insert(status.id.clone(), status);
    }

    pub fn remove(&self, id: &str) {
        self.lock().remove(id);
    }

    pub fn all(&self) -> Vec<PairStatus> {
        self.lock().values().cloned().collect()
    }

    pub fn set_state(&self, id: &str, state: PairState) {
        self.change(id, |status| status.state = state);
    }

    pub fn set_drive(&self, id: &str, drive: String) {
        self.change(id, |status| status.drive = drive);
    }

    pub fn add_problem(&self, id: &str, problem: String) {
        self.change(id, |status| status.problems.push(problem));
    }

    pub fn finish(&self, id: &str, result: Result<PassReport, EngineError>, now_millis: i64) {
        self.change(id, |status| Self::apply_result(status, result, now_millis));
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, PairStatus>> {
        self.statuses
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn change(&self, id: &str, change: impl FnOnce(&mut PairStatus)) {
        let mut statuses = self.lock();
        statuses.get_mut(id).map(change);
    }

    fn apply_result(
        status: &mut PairStatus,
        result: Result<PassReport, EngineError>,
        now_millis: i64,
    ) {
        match result {
            Ok(report) => Self::apply_report(status, &report, now_millis),
            Err(error @ EngineError::TooManyDeletes { .. }) => {
                status.state = PairState::NeedsApproval(error.to_string())
            }
            Err(error) => status.state = PairState::Failed(error.to_string()),
        }
    }

    fn apply_report(status: &mut PairStatus, report: &PassReport, now_millis: i64) {
        status.state = PairState::Idle;
        status.last_synced_millis = Some(now_millis);
        status.last_summary = Some(SyncSummary::of(report));
        status.clashes = report
            .clashes
            .iter()
            .map(|path| path.as_str().to_string())
            .collect();
        status.problems = report
            .failed
            .iter()
            .map(|(path, message)| format!("{path}: {message}"))
            .collect();
        Self::add_recent(status, report, now_millis);
    }

    fn add_recent(status: &mut PairStatus, report: &PassReport, now_millis: i64) {
        let changes = report
            .changes
            .iter()
            .map(|change| Activity::of(change, now_millis));
        status.recent.extend(changes);
        Self::drop_oldest(status);
    }

    fn drop_oldest(status: &mut PairStatus) {
        let extra = status
            .recent
            .len()
            .saturating_sub(PassReport::RECENT_CHANGES);
        status.recent.drain(..extra);
    }
}
