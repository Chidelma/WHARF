use crate::{BrowseError, PeerAddress};

pub struct LocalOnly;

impl LocalOnly {
    pub fn check(peer: PeerAddress) -> Result<(), BrowseError> {
        match peer.local {
            true => Ok(()),
            false => Err(BrowseError::NotLocal),
        }
    }
}
