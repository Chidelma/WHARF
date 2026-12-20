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
        self.for_each_step(|step| self.end_old_share(step))?;
        let count = TransferRunner {
            root: &DriveRoot::open(&self.target.root)?,
            source: self.transfer.source.as_ref(),
            progress: &job.progress,
            now: Clock::now_seconds(),
        }
        .run(self.transfer.action, &self.transfer.plan)?;
        self.for_each_step(|step| self.keep_share(step))?;
        Ok(count)
    }

    fn for_each_step(
        &self,
        work: impl Fn(&TransferStep) -> Result<(), BrowseError>,
    ) -> Result<(), FileError> {
        self.transfer
            .plan
            .steps
            .iter()
            .try_for_each(work)
            .map_err(|error| FileError::Io(error.to_string()))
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
        match self.origin_of(step) == Some(target.clone()) {
            true => Ok(()),
            false => self.keeper.gone(&target),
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
            .find(|origin| origin.path == step.source.relative)
            .map(Spot::full)
    }
}
