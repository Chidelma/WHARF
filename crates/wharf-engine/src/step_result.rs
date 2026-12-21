use wharf_core::RelativePath;

use crate::step_done::StepDone;
use crate::step_problem::StepProblem;
use crate::{RecordEffect, StepKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepResult {
    pub path: RelativePath,
    pub kind: StepKind,
    pub effect: RecordEffect,
}

impl StepResult {
    const CHANGED: &'static str =
        "it changed while Wharf was syncing it; the next pass will sync it";

    pub(crate) fn from_outcome(path: RelativePath, outcome: Result<StepDone, StepProblem>) -> Self {
        let (kind, effect) = Self::kind_and_effect(outcome);
        Self { path, kind, effect }
    }

    fn kind_and_effect(outcome: Result<StepDone, StepProblem>) -> (StepKind, RecordEffect) {
        match outcome {
            Ok(done) => (done.kind, done.effect),
            Err(StepProblem::Changed) => (
                StepKind::Skipped(Self::CHANGED.to_string()),
                RecordEffect::Keep,
            ),
            Err(StepProblem::Failed(message)) => (StepKind::Failed(message), RecordEffect::Keep),
        }
    }
}
