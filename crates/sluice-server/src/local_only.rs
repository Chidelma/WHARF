use crate::{BrowseError, PeerAddress};

pub struct LocalOnly;

impl LocalOnly {
    pub fn check(peer: PeerAddress) -> Result<(), BrowseError> {
        Self::answer(peer.local)
    }

    pub fn check_apps(peer: PeerAddress) -> Result<(), BrowseError> {
        Self::answer(peer.keeps_apps)
    }

    fn answer(local: bool) -> Result<(), BrowseError> {
        match local {
            true => Ok(()),
            false => Err(BrowseError::NotLocal),
        }
    }
}
