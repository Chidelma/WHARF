use std::path::PathBuf;

use sluice_files::{DriveRoot, FileError, TransferAction, TransferRunner, TransferStep};

use crate::{BrowseError, Clock, Job, ShareKeeper, SpaceHold, SpaceRule, Spot, Transfer};

pub struct TransferWork {
    pub origins: Vec<Spot>,
    pub target: Spot,
    pub keeper: ShareKeeper,
    pub rule: SpaceRule,
    pub held: Option<SpaceHold>,
    pub transfer: Transfer,
}

impl TransferWork {
    pub fn run(mut self, job: &Job) {
        let held = self.held.take();
        let result = self.transfer_all(job);
        self.settle(held, result.is_ok());
        job.finish(result);
    }

    fn transfer_all(&self, job: &Job) -> Result<usize, FileError> {
        let plan = &self.transfer.plan;
        let root = DriveRoot::open(&self.target.root)?;
        let runner = TransferRunner {
            root: &root,
            source: self.transfer.source.as_ref(),
            progress: &job.progress,
            now: Clock::now_seconds(),
            from_share: self.origins.iter().any(Spot::is_shared),
        };
        runner.start(plan);
        plan.steps
            .iter()
            .try_for_each(|step| self.transfer_one(&runner, step))?;
        Ok(plan.steps.len())
    }

    fn transfer_one(
        &self,
        runner: &TransferRunner<'_>,
        step: &TransferStep,
    ) -> Result<(), FileError> {
        self.end_old_share(step).map_err(Self::not_saved)?;
        runner.run_step(self.transfer.action, step, &self.transfer.plan.folder)?;
        self.keep_share(step).map_err(Self::not_saved)
    }

    fn not_saved(error: BrowseError) -> FileError {
        FileError::Io(error.to_string())
    }

    fn settle(&self, held: Option<SpaceHold>, done: bool) {
        match done {
            true => held.into_iter().for_each(SpaceHold::keep),
            false => {
                drop(held);
                self.rule.count_again(&self.target);
            }
        }
    }

    fn end_old_share(&self, step: &TransferStep) -> Result<(), BrowseError> {
        let target = self.target_of(step);
        let stays = target.symlink_metadata().is_ok() && !step.replaces;
        match stays || self.origin_of(step).as_ref() == Some(&target) {
            true => Ok(()),
            false => self
                .keeper
                .make_way(self.origin_of(step).as_deref(), &target),
        }
    }

    fn keep_share(&self, step: &TransferStep) -> Result<(), BrowseError> {
        self.origin_of(step)
            .filter(|_| self.transfer.action == TransferAction::Move)
            .map_or(Ok(()), |origin| {
                self.keeper.moved(&origin, &self.target_of(step))
            })
    }

    fn target_of(&self, step: &TransferStep) -> PathBuf {
        self.target.full().join(&step.name)
    }

    fn origin_of(&self, step: &TransferStep) -> Option<PathBuf> {
        self.origins
            .iter()
            .find(|origin| origin.is_item(&step.source))
            .map(Spot::full)
    }
}
