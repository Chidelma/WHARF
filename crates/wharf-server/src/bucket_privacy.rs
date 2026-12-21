use crate::{BrowseError, ServerState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BucketPrivacy {
    mirror: bool,
}

impl BucketPrivacy {
    const PRIVATE: &'static str = "Vaults";
    const SEPARATOR: char = '/';

    pub fn of(state: &ServerState, place: &str) -> Result<Self, BrowseError> {
        Ok(Self {
            mirror: state.is_mirror_bucket(place)?,
        })
    }

    pub fn check(self, path: &str) -> Result<(), BrowseError> {
        Self::refuse(self.hides(path))
    }

    pub fn shows(self, folder: &str, name: &str) -> bool {
        !self.hides_at_top(folder, name)
    }

    fn refuse(hidden: bool) -> Result<(), BrowseError> {
        match hidden {
            true => Err(BrowseError::NotFound),
            false => Ok(()),
        }
    }

    fn hides(self, path: &str) -> bool {
        self.mirror && Self::starts_private(path)
    }

    fn hides_at_top(self, folder: &str, name: &str) -> bool {
        folder.is_empty() && self.mirror && Self::starts_private(name)
    }

    fn starts_private(path: &str) -> bool {
        let first = path.split(Self::SEPARATOR).next().unwrap_or_default();
        first.eq_ignore_ascii_case(Self::PRIVATE)
    }
}
