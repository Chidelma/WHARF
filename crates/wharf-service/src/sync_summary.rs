use wharf_engine::PassReport;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncSummary {
    pub uploaded: u64,
    pub restored: u64,
    pub deleted: u64,
    pub matched: u64,
    pub failed: u64,
    pub skipped: u64,
}

impl SyncSummary {
    pub fn of(report: &PassReport) -> Self {
        Self {
            uploaded: Self::count(report.uploaded),
            restored: Self::count(report.restored),
            deleted: Self::count(report.trashed),
            matched: Self::count(report.matched),
            failed: Self::count(report.failed.len()),
            skipped: Self::count(report.skipped.len()),
        }
    }

    fn count(value: usize) -> u64 {
        u64::try_from(value).unwrap_or(u64::MAX)
    }
}
