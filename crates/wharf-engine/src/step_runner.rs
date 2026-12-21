use std::path::PathBuf;

use wharf_core::{LocalFile, RelativePath, RemoteObject, SyncAction, SyncedFile};

use crate::local_actions::LocalActions;
use crate::step_done::StepDone;
use crate::step_problem::StepProblem;
use crate::{
    CalendarDay, EtagDigest, PlannedStep, RecordEffect, StepKind, StepResult, SyncPair, TrashBin,
};

pub struct StepRunner<'a> {
    pair: &'a SyncPair,
    today: CalendarDay,
}

impl<'a> StepRunner<'a> {
    const NO_TRASH_NAME: &'static str = "the path is too long for the deleted area";

    pub fn new(pair: &'a SyncPair, today: CalendarDay) -> Self {
        Self { pair, today }
    }

    pub async fn run(&self, step: PlannedStep) -> StepResult {
        let outcome = self.perform(&step).await;
        StepResult::from_outcome(step.path, outcome)
    }

    async fn perform(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        match step.action {
            SyncAction::Upload => self.upload(step).await,
            SyncAction::Trash => self.trash(step).await,
            SyncAction::ForgetRecord => Ok(StepDone::new(StepKind::Forgot, RecordEffect::Remove)),
            SyncAction::CompareContent => self.compare(step).await,
            SyncAction::Nothing => Ok(StepDone::new(StepKind::Nothing, RecordEffect::Keep)),
        }
    }

    async fn upload(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        self.expect_local(&step.path, &step.state.local)?;
        self.expect_remote(&step.path, &step.state.remote).await?;
        let (local, remote) = self.send_and_check(&step.path, &step.state.local).await?;
        Ok(StepDone::new(
            StepKind::Uploaded,
            Self::record(local, remote),
        ))
    }

    async fn trash(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        self.expect_remote(&step.path, &step.state.remote).await?;
        let target = TrashBin::path_for(&step.path, &self.today)
            .ok_or_else(|| StepProblem::Failed(Self::NO_TRASH_NAME.to_string()))?;
        self.pair.remote.copy(&step.path, &target).await?;
        self.pair.remote.delete(&step.path).await?;
        Ok(StepDone::new(StepKind::Trashed, RecordEffect::Remove))
    }

    async fn compare(&self, step: &PlannedStep) -> Result<StepDone, StepProblem> {
        let local = step.state.local.clone().ok_or(StepProblem::Changed)?;
        let remote = step.state.remote.clone().ok_or(StepProblem::Changed)?;
        let matched = self.matches_by_digest(&step.path, &remote).await?;
        self.after_digest(step, matched, local, remote).await
    }

    async fn after_digest(
        &self,
        step: &PlannedStep,
        matched: bool,
        local: LocalFile,
        remote: RemoteObject,
    ) -> Result<StepDone, StepProblem> {
        match matched {
            true => Ok(StepDone::new(
                StepKind::Matched,
                Self::record(local, remote),
            )),
            false => self.upload(step).await,
        }
    }

    async fn matches_by_digest(
        &self,
        path: &RelativePath,
        remote: &RemoteObject,
    ) -> Result<bool, StepProblem> {
        let expected = EtagDigest::md5_hex(&remote.etag);
        let file = self.pair.local.path_of(path);
        Self::digest_matches(expected, file).await
    }

    async fn digest_matches(expected: Option<String>, file: PathBuf) -> Result<bool, StepProblem> {
        match expected {
            Some(expected) => Ok(
                tokio::task::spawn_blocking(move || LocalActions::md5_hex(&file)).await??
                    == expected,
            ),
            None => Ok(false),
        }
    }

    async fn send_and_check(
        &self,
        path: &RelativePath,
        expected: &Option<LocalFile>,
    ) -> Result<(LocalFile, RemoteObject), StepProblem> {
        let file = self.pair.local.path_of(path);
        let remote = self.pair.remote.upload(path, &file).await?;
        self.expect_local(path, expected)?;
        let local = expected.clone().ok_or(StepProblem::Changed)?;
        Ok((local, remote))
    }

    fn expect_local(
        &self,
        path: &RelativePath,
        expected: &Option<LocalFile>,
    ) -> Result<(), StepProblem> {
        let now = self.pair.local.stat(path)?;
        Self::expect_same(&now, expected)
    }

    async fn expect_remote(
        &self,
        path: &RelativePath,
        expected: &Option<RemoteObject>,
    ) -> Result<(), StepProblem> {
        let now = self.pair.remote.head(path).await?;
        Self::expect_same(&now, expected)
    }

    fn expect_same<T: PartialEq>(now: &T, expected: &T) -> Result<(), StepProblem> {
        match now == expected {
            true => Ok(()),
            false => Err(StepProblem::Changed),
        }
    }

    fn record(local: LocalFile, remote: RemoteObject) -> RecordEffect {
        RecordEffect::Set(SyncedFile::new(local, remote))
    }
}
