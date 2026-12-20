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

    pub fn moved(&self, from: &Path, to: &Path) -> Result<(), BrowseError> {
        let (from, to) = (self.place_of(from), self.place_of(to));
        self.change(|book| Self::move_shares(book, from, to))
    }

    pub fn new_at(&self, path: &Path) -> Result<(), BrowseError> {
        match path.exists() {
            true => Ok(()),
            false => self.gone(path),
        }
    }

    pub fn gone(&self, path: &Path) -> Result<(), BrowseError> {
        let place = self.place_of(path);
        self.change(|book| place.iter().for_each(|place| book.gone(place)))
    }

    fn change(&self, change: impl FnOnce(&mut ShareBook)) -> Result<(), BrowseError> {
        Ok(self.people.shares().change(change)?)
    }

    fn move_shares(book: &mut ShareBook, from: Option<SharePlace>, to: Option<SharePlace>) {
        let same_owner = from.as_ref().map(|place| &place.owner) == to.as_ref().map(|to| &to.owner);
        match (from, to.filter(|_| same_owner)) {
            (Some(from), Some(to)) => book.moved(&from, &to),
            (Some(from), None) => book.gone(&from),
            (None, _) => {}
        }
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
