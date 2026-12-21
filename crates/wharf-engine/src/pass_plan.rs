use std::collections::{BTreeMap, BTreeSet};

use wharf_core::{LocalFile, RelativePath, RemoteObject, SyncAction, SyncRecord};
use wharf_local::IgnoreRules;

use crate::{CaseClash, PlannedStep, TrashBin};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PassPlan {
    pub steps: Vec<PlannedStep>,
    pub clashes: Vec<RelativePath>,
    pub known: BTreeSet<RelativePath>,
}

impl PassPlan {
    pub fn build(
        local: &BTreeMap<RelativePath, LocalFile>,
        remote: &BTreeMap<RelativePath, RemoteObject>,
        record: &SyncRecord,
        rules: &IgnoreRules,
    ) -> Self {
        let known = Self::all_paths(local, remote, record, rules);
        let clashes = CaseClash::find(&known);
        let steps = Self::steps(&known, &clashes, local, remote, record);
        Self {
            steps,
            clashes: clashes.into_iter().collect(),
            known,
        }
    }

    pub fn count(&self, action: SyncAction) -> usize {
        self.steps
            .iter()
            .filter(|step| step.action == action)
            .count()
    }

    pub fn into_phases(self) -> (Vec<PlannedStep>, Vec<PlannedStep>) {
        let (deletes, others): (Vec<PlannedStep>, Vec<PlannedStep>) =
            self.steps.into_iter().partition(PlannedStep::trashes);
        (others, deletes)
    }

    fn all_paths(
        local: &BTreeMap<RelativePath, LocalFile>,
        remote: &BTreeMap<RelativePath, RemoteObject>,
        record: &SyncRecord,
        rules: &IgnoreRules,
    ) -> BTreeSet<RelativePath> {
        local
            .keys()
            .chain(remote.keys())
            .chain(record.entries().map(|(path, _)| path))
            .filter(|path| Self::counts(path, rules))
            .cloned()
            .collect()
    }

    fn counts(path: &RelativePath, rules: &IgnoreRules) -> bool {
        if TrashBin::holds(path) {
            return false;
        }
        !rules.is_ignored_path(path)
    }

    fn steps(
        known: &BTreeSet<RelativePath>,
        clashes: &BTreeSet<RelativePath>,
        local: &BTreeMap<RelativePath, LocalFile>,
        remote: &BTreeMap<RelativePath, RemoteObject>,
        record: &SyncRecord,
    ) -> Vec<PlannedStep> {
        known
            .difference(clashes)
            .map(|path| PlannedStep::for_path(path, local, remote, record))
            .filter(PlannedStep::needs_work)
            .collect()
    }
}
