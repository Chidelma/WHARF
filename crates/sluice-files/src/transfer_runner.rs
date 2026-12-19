use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::{
    CopySource, DriveRoot, FileError, TransferAction, TransferPlan, TransferProgress, TransferStep,
    TrashBin, TreeCopier,
};

pub struct TransferRunner<'a> {
    pub root: &'a DriveRoot,
    pub source: &'a dyn CopySource,
    pub progress: &'a TransferProgress,
    pub now: u64,
}

impl TransferRunner<'_> {
    pub fn run(&self, action: TransferAction, plan: &TransferPlan) -> Result<usize, FileError> {
        let total = plan
            .steps
            .iter()
            .map(|step| self.source.size_of(&step.source.full()))
            .sum();
        self.progress.set_total(total);
        for step in &plan.steps {
            self.run_step(action, step, &plan.folder)?;
        }
        Ok(plan.steps.len())
    }

    fn run_step(
        &self,
        action: TransferAction,
        step: &TransferStep,
        folder: &Path,
    ) -> Result<(), FileError> {
        self.make_room(step, folder)?;
        match action {
            TransferAction::Copy => self.copier().copy(&step.source.full(), folder, &step.name),
            TransferAction::Move => self.move_step(step, folder),
        }
    }

    fn copier(&self) -> TreeCopier<'_> {
        TreeCopier {
            source: self.source,
            progress: self.progress,
        }
    }

    fn make_room(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        match step.replaces && step.source.full() != folder.join(&step.name) {
            true => self.trash_existing(folder, &step.name),
            false => Ok(()),
        }
    }

    fn trash_existing(&self, folder: &Path, name: &str) -> Result<(), FileError> {
        let relative = self.root.relative_of(&folder.join(name));
        let existing = self.root.item(&relative)?;
        TrashBin::open(self.root).put(&existing, self.now)?;
        Ok(())
    }

    fn move_step(&self, step: &TransferStep, folder: &Path) -> Result<(), FileError> {
        let target = folder.join(&step.name);
        let size = self.source.size_of(&step.source.full());
        let renamed = fs::rename(step.source.full(), &target);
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
        self.copier()
            .copy(&step.source.full(), folder, &step.name)?;
        let source = step.source.full();
        let folder_source = source.is_dir();
        Ok(Self::remove(&source, folder_source)?)
    }

    fn remove(path: &Path, folder: bool) -> std::io::Result<()> {
        match folder {
            true => fs::remove_dir_all(path),
            false => fs::remove_file(path),
        }
    }
}
