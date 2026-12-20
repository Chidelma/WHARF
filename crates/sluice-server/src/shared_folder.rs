use std::fs;
use std::path::Path;

use crate::BrowseError;

pub struct SharedFolder;

impl SharedFolder {
    const MARK: &'static str = ".sluice-shared";

    pub fn prepare(folder: &Path, current: Option<&Path>) -> Result<(), BrowseError> {
        Self::check_not_left_behind(folder, current)?;
        Self::check_ours(folder, current)?;
        fs::create_dir_all(folder).map_err(Self::not_made)?;
        fs::write(folder.join(Self::MARK), "").map_err(Self::not_made)
    }

    fn check_ours(folder: &Path, current: Option<&Path>) -> Result<(), BrowseError> {
        let fine = [
            current == Some(folder),
            folder.symlink_metadata().is_err(),
            Self::is_real_folder(folder) && Self::is_marked_or_empty(folder),
        ];
        match fine.contains(&true) {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(format!(
                "This drive already has {}, and Sluice did not make it. Everyone would see what is in it. Rename it first, then choose this drive again",
                folder.display()
            ))),
        }
    }

    fn check_not_left_behind(folder: &Path, current: Option<&Path>) -> Result<(), BrowseError> {
        let in_use = current.is_some_and(|current| !Self::is_empty(current));
        match in_use && !folder.is_dir() {
            true => Err(BrowseError::BadSetting(format!(
                "The shared files are not in {} yet. Copy the whole Shared folder there first, then choose this drive again",
                folder.display()
            ))),
            false => Ok(()),
        }
    }

    fn is_real_folder(folder: &Path) -> bool {
        folder
            .symlink_metadata()
            .is_ok_and(|details| details.is_dir())
    }

    fn is_marked_or_empty(folder: &Path) -> bool {
        folder.join(Self::MARK).is_file() || Self::is_empty(folder)
    }

    fn is_empty(folder: &Path) -> bool {
        fs::read_dir(folder).map_or(true, |items| {
            items.flatten().all(|item| item.file_name() == Self::MARK)
        })
    }

    fn not_made(error: std::io::Error) -> BrowseError {
        BrowseError::BadSetting(format!("the Shared folder cannot be made: {error}"))
    }
}
