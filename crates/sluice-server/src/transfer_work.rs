use std::path::PathBuf;

use sluice_files::{DriveRoot, FileError, TransferAction, TransferRunner, TransferStep};

use crate::{BrowseError, Clock, Job, ShareKeeper, SpaceHold, Spot, Transfer};

pub struct TransferWork {
    pub origins: Vec<Spot>,
    pub target: Spot,
    pub keeper: ShareKeeper,
    pub held: Option<SpaceHold>,
    pub transfer: Transfer,
}

impl TransferWork {
    pub fn run(mut self, job: &Job) {
        let held = self.held.take();
        let result = self.transfer_all(job);
        let kept = held.filter(|_| result.is_ok());
        kept.into_iter().for_each(SpaceHold::keep);
        job.finish(result);
    }

    fn transfer_all(&self, job: &Job) -> Result<usize, FileError> {
        let plan = &self.transfer.plan;
        let runner = TransferRunner {
            root: &DriveRoot::open(&self.target.root)?,
            source: self.transfer.source.as_ref(),
            progress: &job.progress,
            now: Clock::now_seconds(),
            from_share: self.origins.iter().any(Spot::is_shared),
            make_way: &|step| self.end_old_share(step).map_err(Self::not_saved),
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
        runner.run_step(self.transfer.action, step, &self.transfer.plan.folder)?;
        self.keep_share(step).map_err(Self::not_saved)
    }

    fn not_saved(error: BrowseError) -> FileError {
        FileError::Io(error.to_string())
    }

    fn end_old_share(&self, step: &TransferStep) -> Result<(), BrowseError> {
        let origin = self.origin_of(step);
        self.keeper
            .make_way(origin.as_deref(), &self.target_of(step))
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
