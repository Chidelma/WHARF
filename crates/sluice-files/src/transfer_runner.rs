use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::{
    CopySource, DriveRoot, FileError, PartCopy, TransferAction, TransferPlan, TransferProgress,
    TransferStep, TrashBin,
};

pub struct TransferRunner<'a> {
    pub root: &'a DriveRoot,
    pub source: &'a dyn CopySource,
    pub progress: &'a TransferProgress,
    pub now: u64,
    pub from_share: bool,
}

impl TransferRunner<'_> {
    pub fn run(&self, action: TransferAction, plan: &TransferPlan) -> Result<usize, FileError> {
        self.start(plan);
        plan.steps
            .iter()
            .try_for_each(|step| self.run_step(action, step, &plan.folder))?;
        Ok(plan.steps.len())
    }

    pub fn start(&self, plan: &TransferPlan) {
        let total = plan
            .steps
            .iter()
            .map(|step| self.source.size_of(&step.source.full()))
            .sum();
        self.progress.set_total(total);
    }

    pub fn run_step(
        &self,
        action: TransferAction,
        step: &TransferStep,
        folder: &Path,
    ) -> Result<(), FileError> {
        match (action, self.leaves_owner(step)) {
            (TransferAction::Copy, _) => self.copy_step(step, folder),
            (TransferAction::Move, true) => self.copy_then_trash(step, folder),
            (TransferAction::Move, false) => self.move_step(step, folder),
        }
    }

    fn leaves_owner(&self, step: &TransferStep) -> bool {
        self.from_share && step.source.root != self.root.real()
    }

    fn copy_step(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        let part = PartCopy::make(self.source, &step.source.full(), folder, self.progress)?;
        self.make_room(step, folder)
            .and_then(|()| part.place(&folder.join(&step.name)))
            .inspect_err(|_| part.remove())
    }

    fn copy_then_trash(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        self.copy_step(step, folder)?;
        let owner = DriveRoot::open(&step.source.root)?;
        TrashBin::open(&owner).put(&step.source, self.now)?;
        Ok(())
    }

    fn make_room(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        let target = folder.join(&step.name);
        let free = step.source.full() == target || target.symlink_metadata().is_err();
        match (free, step.replaces) {
            (true, _) => Ok(()),
            (false, true) => self.trash_existing(&target),
            (false, false) => Err(FileError::Clash {
                names: vec![step.name.clone()],
            }),
        }
    }

    fn trash_existing(&self, target: &Path) -> Result<(), FileError> {
        let existing = self.root.item(&self.root.relative_of(target))?;
        TrashBin::open(self.root).put(&existing, self.now)?;
        Ok(())
    }

    fn move_step(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        self.make_room(step, folder)?;
        let size = self.source.size_of(&step.source.full());
        let renamed = fs::rename(step.source.full(), folder.join(&step.name));
        self.after_rename(renamed, step, folder, size)
    }

    fn after_rename(
        &self,
        renamed: std::io::Result<()>,
        step: &TransferStep,
        folder: &Path,
        size: u64,
    ) -> Result<(), FileError> {
        match renamed {
            Ok(()) => self.count_moved(size),
            Err(error) if error.kind() == ErrorKind::CrossesDevices => {
                self.copy_then_remove(step, folder)
            }
            Err(error) => Err(error.into()),
        }
    }

    fn count_moved(&self, size: u64) -> Result<(), FileError> {
        self.progress.add_done(size);
        Ok(())
    }

    fn copy_then_remove(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        self.copy_step(step, folder)?;
        Ok(PartCopy::remove_item(&step.source.full())?)
    }
}
