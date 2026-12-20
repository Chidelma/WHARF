use std::fs;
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
    pub make_way: &'a dyn Fn(&TransferStep) -> Result<(), FileError>,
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
        match action {
            TransferAction::Copy => self.copy_step(step, folder),
            TransferAction::Move => self.move_step(step, folder),
        }
    }

    fn move_step(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        let one_disk = PartCopy::can_rename(&step.source.parent, folder)?;
        match one_disk && !self.leaves_owner(step) {
            true => self.rename_step(step, folder),
            false => self.copy_then_trash(step, folder),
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
        match step.source.full() == target {
            true => Ok(()),
            false => self.clear(step, &target),
        }
    }

    fn clear(&self, step: &TransferStep, target: &Path) -> Result<(), FileError> {
        match (target.symlink_metadata().is_ok(), step.replaces) {
            (false, _) => (self.make_way)(step),
            (true, true) => self.trash_existing(step, target),
            (true, false) => Err(FileError::Clash {
                names: vec![step.name.clone()],
            }),
        }
    }

    fn trash_existing(&self, step: &TransferStep, target: &Path) -> Result<(), FileError> {
        (self.make_way)(step)?;
        let existing = self.root.item(&self.root.relative_of(target))?;
        TrashBin::open(self.root).put(&existing, self.now)?;
        Ok(())
    }

    fn rename_step(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        self.make_room(step, folder)?;
        let size = self.source.size_of(&step.source.full());
        fs::rename(step.source.full(), folder.join(&step.name))?;
        self.progress.add_done(size);
        Ok(())
    }
}
