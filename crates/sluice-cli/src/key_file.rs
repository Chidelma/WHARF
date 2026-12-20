use std::io::Write;
use std::path::{Path, PathBuf};

use tempfile::{NamedTempFile, PersistError};

use crate::CliError;

pub struct KeyFile {
    path: PathBuf,
    draft: NamedTempFile,
    replace: bool,
}

impl KeyFile {
    const TAKEN: &'static str =
        "the file is there already. Choose another name, or remove the file";
    const HERE: &'static str = ".";

    pub fn prepare(path: PathBuf, replace: bool) -> Result<Self, CliError> {
        Self::check_free(&path, replace)?;
        let folder = path.parent().filter(|part| !part.as_os_str().is_empty());
        let folder = folder.unwrap_or(Path::new(Self::HERE));
        let draft = NamedTempFile::new_in(folder)
            .map_err(|error| Self::problem(&path, &error.to_string()))?;
        Ok(Self {
            path,
            draft,
            replace,
        })
    }

    pub fn save(mut self, text: &str) -> Result<PathBuf, CliError> {
        self.draft
            .write_all(text.as_bytes())
            .and_then(|()| self.draft.as_file().sync_all())
            .map_err(|error| Self::problem(&self.path, &error.to_string()))?;
        Self::persist(self.draft, &self.path, self.replace)
            .map_err(|error| Self::problem(&self.path, &error.to_string()))?;
        Ok(self.path)
    }

    fn persist(draft: NamedTempFile, path: &Path, replace: bool) -> Result<(), PersistError> {
        match replace {
            true => draft.persist(path).map(drop),
            false => draft.persist_noclobber(path).map(drop),
        }
    }

    fn check_free(path: &Path, replace: bool) -> Result<(), CliError> {
        (replace || !path.exists())
            .then_some(())
            .ok_or_else(|| Self::problem(path, Self::TAKEN))
    }

    fn problem(path: &Path, reason: &str) -> CliError {
        CliError::KeyFile {
            path: path.display().to_string(),
            reason: reason.to_string(),
        }
    }
}
