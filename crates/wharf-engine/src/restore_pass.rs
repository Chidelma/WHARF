use std::collections::{BTreeMap, BTreeSet};

use futures_util::StreamExt;
use futures_util::stream;
use wharf_core::{RelativePath, RemoteObject, SyncRecord};
use wharf_local::IgnoreRules;

use crate::restore_step::RestoreStep;
use crate::{CaseClash, EngineError, PassOptions, PassReport, StepResult, SyncPair, TrashBin};

pub struct RestorePass;

impl RestorePass {
    pub async fn run(
        pair: &SyncPair,
        options: &PassOptions,
        progress: &(dyn Fn(u64, u64) + Sync),
    ) -> Result<PassReport, EngineError> {
        let listing = pair.remote.list().await?;
        let wanted = Self::wanted(&listing.objects, &pair.rules);
        let clashes = CaseClash::find(&wanted.keys().cloned().collect());
        let steps = Self::without(wanted, &clashes);
        let mut report = PassReport {
            clashes: clashes.into_iter().collect(),
            ..PassReport::default()
        };
        let record = Self::copy_all(pair, options, steps, &mut report, progress).await;
        pair.record.save(&record)?;
        Ok(report)
    }

    fn wanted(
        objects: &BTreeMap<RelativePath, RemoteObject>,
        rules: &IgnoreRules,
    ) -> BTreeMap<RelativePath, RemoteObject> {
        objects
            .iter()
            .filter(|(path, _)| Self::restores(path, rules))
            .map(|(path, object)| (path.clone(), object.clone()))
            .collect()
    }

    fn restores(path: &RelativePath, rules: &IgnoreRules) -> bool {
        if TrashBin::holds(path) {
            return false;
        }
        !rules.is_ignored_path(path)
    }

    fn without(
        mut steps: BTreeMap<RelativePath, RemoteObject>,
        clashes: &BTreeSet<RelativePath>,
    ) -> BTreeMap<RelativePath, RemoteObject> {
        steps.retain(|path, _| !clashes.contains(path));
        steps
    }

    async fn copy_all(
        pair: &SyncPair,
        options: &PassOptions,
        steps: BTreeMap<RelativePath, RemoteObject>,
        report: &mut PassReport,
        progress: &(dyn Fn(u64, u64) + Sync),
    ) -> SyncRecord {
        let total = Self::count(steps.len());
        let mut record = SyncRecord::new();
        let mut done = 0;
        progress(done, total);
        let mut results = stream::iter(steps)
            .map(|(path, remote)| RestoreStep::run(pair, path, remote))
            .buffer_unordered(options.parallel_transfers.max(1));
        while let Some(result) = results.next().await {
            Self::keep(result, &mut record, report);
            done += 1;
            progress(done, total);
        }
        record
    }

    fn keep(result: StepResult, record: &mut SyncRecord, report: &mut PassReport) {
        result.effect.apply(&result.path, record);
        report.add(result);
    }

    fn count(value: usize) -> u64 {
        u64::try_from(value).unwrap_or(u64::MAX)
    }
}
