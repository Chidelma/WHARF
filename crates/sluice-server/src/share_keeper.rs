use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sluice_accounts::{ShareBook, SharePlace};

use crate::{BrowseError, PeopleBoard, VaultFolder};

#[derive(Clone)]
pub struct ShareKeeper {
    people: Arc<PeopleBoard>,
    drives: Vec<(String, PathBuf)>,
}

impl ShareKeeper {
    pub fn new(people: Arc<PeopleBoard>, drives: Vec<(String, PathBuf)>) -> Self {
        Self { people, drives }
    }

    pub fn make_way(&self, from: Option<&Path>, to: &Path) -> Result<(), BrowseError> {
        let from = from.and_then(|from| self.place_of(from));
        let drives = self.drives_under(to);
        let to = self.place_of(to);
        self.change(|book| {
            to.iter()
                .for_each(|place| book.make_way(from.as_ref(), place));
            drives.iter().for_each(|drive| book.close_drive(drive));
        })
    }

    pub fn make_way_when_free(&self, from: &Path, to: &Path) -> Result<(), BrowseError> {
        match Self::is_missing(to) {
            true => self.make_way(Some(from), to),
            false => Ok(()),
        }
    }

    pub fn moved(&self, from: &Path, to: &Path) -> Result<(), BrowseError> {
        match (self.place_of(from), self.place_of(to)) {
            (Some(from), Some(to)) if from.owner == to.owner => {
                self.change(|book| book.moved(&from, &to))
            }
            _ => self.gone(from),
        }
    }

    pub fn new_at(&self, path: &Path) -> Result<(), BrowseError> {
        let missing = path.ancestors().take_while(|path| Self::is_missing(path));
        missing
            .last()
            .filter(|top| self.is_in_vault(top))
            .map_or(Ok(()), |top| self.gone(top))
    }

    pub fn gone(&self, path: &Path) -> Result<(), BrowseError> {
        let place = self.place_of(path);
        let drives = self.drives_under(path);
        self.change(|book| {
            place.iter().for_each(|place| book.gone(place));
            drives.iter().for_each(|drive| book.close_drive(drive));
        })
    }

    fn is_missing(path: &Path) -> bool {
        path.symlink_metadata()
            .is_err_and(|error| error.kind() == ErrorKind::NotFound)
    }

    fn is_in_vault(&self, path: &Path) -> bool {
        self.place_of(path)
            .is_some_and(|place| !place.path.is_empty())
    }

    fn drives_under(&self, path: &Path) -> Vec<String> {
        self.drives
            .iter()
            .filter(|(_, root)| VaultFolder::on_drive(root).starts_with(path))
            .map(|(drive, _)| drive.clone())
            .collect()
    }

    fn change(&self, change: impl FnOnce(&mut ShareBook)) -> Result<(), BrowseError> {
        Ok(self.people.shares().change(change)?)
    }

    fn place_of(&self, path: &Path) -> Option<SharePlace> {
        self.drives
            .iter()
            .find_map(|(drive, root)| Self::place_on(drive, root, path))
    }

    fn place_on(drive: &str, root: &Path, path: &Path) -> Option<SharePlace> {
        let inside = path.strip_prefix(VaultFolder::on_drive(root)).ok()?;
        let parts: Vec<String> = inside
            .iter()
            .map(|part| part.to_string_lossy().into_owned())
            .collect();
        let (owner, rest) = parts.split_first()?;
        Some(SharePlace::new(owner, drive, &rest.join("/")))
    }
}
