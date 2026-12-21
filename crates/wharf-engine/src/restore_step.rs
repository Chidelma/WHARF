use std::fs;
use std::path::{Path, PathBuf};

use wharf_core::{LocalFile, RelativePath, RemoteObject, SyncedFile};

use crate::step_done::StepDone;
use crate::step_problem::StepProblem;
use crate::{RecordEffect, StepKind, StepResult, SyncPair};

pub struct RestoreStep;

impl RestoreStep {
    const PART_SUFFIX: &'static str = ".wharf-part";

    pub async fn run(pair: &SyncPair, path: RelativePath, remote: RemoteObject) -> StepResult {
        let outcome = Self::restore(pair, &path, remote).await;
        StepResult::from_outcome(path, outcome)
    }

    async fn restore(
        pair: &SyncPair,
        path: &RelativePath,
        remote: RemoteObject,
    ) -> Result<StepDone, StepProblem> {
        let present = pair.local.stat(path)?;
        let local = Self::bring(pair, path, present, &remote).await?;
        Ok(StepDone::new(
            StepKind::Restored,
            RecordEffect::Set(SyncedFile::new(local, remote)),
        ))
    }

    async fn bring(
        pair: &SyncPair,
        path: &RelativePath,
        present: Option<LocalFile>,
        remote: &RemoteObject,
    ) -> Result<LocalFile, StepProblem> {
        match present.filter(|file| file.size == remote.size) {
            Some(file) => Ok(file),
            None => Self::download(pair, path).await,
        }
    }

    async fn download(pair: &SyncPair, path: &RelativePath) -> Result<LocalFile, StepProblem> {
        let target = pair.local.path_of(path);
        let part = Self::part_path(&target);
        Self::prepare_parent(&target)?;
        let fetched = pair.remote.download(path, &part).await;
        fetched.inspect_err(|_| Self::discard(&part))?;
        fs::rename(&part, &target)?;
        pair.local.stat(path)?.ok_or(StepProblem::Changed)
    }

    fn part_path(target: &Path) -> PathBuf {
        let mut name = target.as_os_str().to_owned();
        name.push(Self::PART_SUFFIX);
        PathBuf::from(name)
    }

    fn prepare_parent(target: &Path) -> std::io::Result<()> {
        let parent = target.parent().unwrap_or(Path::new(""));
        fs::create_dir_all(parent)
    }

    fn discard(part: &Path) {
        fs::remove_file(part).ok();
    }
}
