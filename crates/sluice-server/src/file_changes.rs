use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::SystemTime;

use sluice_files::{
    DriveRoot, FileError, ItemName, ItemPath, TrashBin, TrashRecord, UnfinishedWork,
};

use crate::{BrowseError, Clock};

pub struct FileChanges;

impl FileChanges {
    pub fn new_folder(root: &Path, folder: &str, name: &str) -> Result<String, BrowseError> {
        let item = DriveRoot::open(root)?.new_item(folder, name)?;
        let made = fs::create_dir(item.full());
        Self::clash_when_exists(made, &item)?;
        Ok(item.relative)
    }

    pub fn rename(root: &Path, path: &str, name: &str) -> Result<String, BrowseError> {
        let drive = DriveRoot::open(root)?;
        let item = drive.item(path)?;
        let target = item.parent.join(ItemName::check(name)?);
        Self::check_free(&item, &target, name)?;
        fs::rename(item.full(), &target).map_err(FileError::from)?;
        Ok(drive.relative_of(&target))
    }

    pub fn trash(
        root: &Path,
        paths: &[String],
        leave: &dyn Fn(&Path) -> Result<(), BrowseError>,
    ) -> Result<Vec<String>, BrowseError> {
        let drive = DriveRoot::open(root)?;
        let bin = TrashBin::open(&drive);
        let now = Clock::now_seconds();
        bin.purge(now)?;
        let items = paths
            .iter()
            .map(|path| drive.item(path))
            .collect::<Result<Vec<_>, _>>()?;
        let records = items
            .iter()
            .map(|item| {
                leave(&root.join(&item.relative))?;
                Ok(bin.put(item, now)?)
            })
            .collect::<Result<Vec<_>, BrowseError>>()?;
        Ok(records.into_iter().map(|record| record.path).collect())
    }

    pub fn trash_list(root: &Path) -> Result<Vec<TrashRecord>, BrowseError> {
        let drive = DriveRoot::open(root)?;
        Ok(TrashBin::open(&drive).list())
    }

    pub fn restore(root: &Path, ids: &[String]) -> Result<Vec<String>, BrowseError> {
        let drive = DriveRoot::open(root)?;
        Ok(TrashBin::open(&drive).restore(ids)?)
    }

    pub fn empty_trash(root: &Path) -> Result<usize, BrowseError> {
        let drive = DriveRoot::open(root)?;
        let count = TrashBin::open(&drive).clear()?;
        UnfinishedWork::remove_old(drive.real(), SystemTime::now())?;
        Ok(count)
    }

    fn clash_when_exists(made: std::io::Result<()>, item: &ItemPath) -> Result<(), BrowseError> {
        match made {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                Err(BrowseError::Clash(vec![item.name.clone()]))
            }
            other => Ok(other.map_err(FileError::from)?),
        }
    }

    fn check_free(item: &ItemPath, target: &Path, name: &str) -> Result<(), BrowseError> {
        match Self::taken_by_other(&item.full(), target) {
            true => Err(BrowseError::Clash(vec![name.to_string()])),
            false => Ok(()),
        }
    }

    fn taken_by_other(source: &Path, target: &Path) -> bool {
        let taken = fs::symlink_metadata(target).is_ok();
        taken && fs::canonicalize(source).ok() != fs::canonicalize(target).ok()
    }
}
