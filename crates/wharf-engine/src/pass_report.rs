use std::collections::VecDeque;

use wharf_core::RelativePath;
use wharf_local::LocalScan;
use wharf_s3::RemoteListing;

use crate::{ChangeKind, FileChange, PassPlan, StepKind, StepResult};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassReport {
    pub uploaded: usize,
    pub restored: usize,
    pub trashed: usize,
    pub purged: usize,
    pub matched: usize,
    pub clashes: Vec<RelativePath>,
    pub skipped: Vec<(String, String)>,
    pub failed: Vec<(RelativePath, String)>,
    pub changes: VecDeque<FileChange>,
}

impl PassReport {
    const NOT_A_SAFE_PATH: &'static str = "the object key is not a safe file path";
    pub const RECENT_CHANGES: usize = 50;

    pub fn starting(scan: &LocalScan, listing: &RemoteListing, plan: &PassPlan) -> Self {
        let mut report = Self {
            clashes: plan.clashes.clone(),
            ..Self::default()
        };
        report.add_skipped_scan(scan);
        report.add_skipped_listing(listing);
        report
    }

    pub fn add(&mut self, result: StepResult) {
        self.note_change(&result);
        self.count(result);
    }

    fn note_change(&mut self, result: &StepResult) {
        if let Some(kind) = ChangeKind::of(&result.kind) {
            self.keep(FileChange {
                path: result.path.as_str().to_string(),
                kind,
            });
        }
    }

    fn keep(&mut self, change: FileChange) {
        self.changes.push_back(change);
        self.drop_oldest();
    }

    fn drop_oldest(&mut self) {
        if self.changes.len() > Self::RECENT_CHANGES {
            self.changes.pop_front();
        }
    }

    fn count(&mut self, result: StepResult) {
        match result.kind {
            StepKind::Uploaded => self.uploaded += 1,
            StepKind::Restored => self.restored += 1,
            StepKind::Trashed => self.trashed += 1,
            StepKind::Matched => self.matched += 1,
            StepKind::Skipped(reason) => self
                .skipped
                .push((result.path.as_str().to_string(), reason)),
            StepKind::Failed(message) => self.failed.push((result.path, message)),
            StepKind::Forgot | StepKind::Nothing => {}
        }
    }

    pub fn changed_anything(&self) -> bool {
        self.uploaded + self.trashed + self.purged > 0
    }

    pub fn add_purge(&mut self, path: RelativePath, result: Result<(), String>) {
        match result {
            Ok(()) => self.purged += 1,
            Err(message) => self.failed.push((path, message)),
        }
    }

    fn add_skipped_scan(&mut self, scan: &LocalScan) {
        for entry in &scan.skipped {
            self.skipped
                .push((entry.path.clone(), entry.reason.to_string()));
        }
    }

    fn add_skipped_listing(&mut self, listing: &RemoteListing) {
        for key in &listing.skipped {
            self.skipped
                .push((key.clone(), Self::NOT_A_SAFE_PATH.to_string()));
        }
    }
}
