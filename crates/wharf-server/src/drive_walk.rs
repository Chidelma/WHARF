use std::fs;
use std::path::Path;

use wharf_files::ItemName;

use crate::{BrowseError, CrossNames, CrossStep};

pub struct DriveWalk;

impl DriveWalk {
    pub fn steps(item: &Path, base: &str) -> Result<Vec<CrossStep>, BrowseError> {
        let mut steps = Vec::new();
        Self::add(item, base, &mut steps)?;
        Ok(steps)
    }

    fn add(item: &Path, target: &str, steps: &mut Vec<CrossStep>) -> Result<(), BrowseError> {
        let metadata = fs::symlink_metadata(item).map_err(Self::unreadable)?;
        match (metadata.is_dir(), metadata.is_file()) {
            (true, _) => Self::add_folder(item, target, steps),
            (false, true) => {
                steps.push(Self::step_of(item, target, metadata.len()));
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn add_folder(
        folder: &Path,
        target: &str,
        steps: &mut Vec<CrossStep>,
    ) -> Result<(), BrowseError> {
        let entries = fs::read_dir(folder).map_err(Self::unreadable)?;
        for entry in entries.filter_map(Result::ok) {
            Self::add_entry(&entry.path(), target, steps)?;
        }
        Ok(())
    }

    fn add_entry(path: &Path, target: &str, steps: &mut Vec<CrossStep>) -> Result<(), BrowseError> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match ItemName::is_hidden_from_apps(&name) {
            true => Ok(()),
            false => Self::add(path, &CrossNames::join(target, &name), steps),
        }
    }

    fn step_of(item: &Path, target: &str, size: u64) -> CrossStep {
        CrossStep {
            source: item.to_string_lossy().into_owned(),
            target: target.to_string(),
            size,
        }
    }

    fn unreadable(error: std::io::Error) -> BrowseError {
        BrowseError::Unreadable(error.to_string())
    }
}
