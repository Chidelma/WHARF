use std::collections::BTreeSet;

use crate::BrowseError;

pub struct SharingPaths;

impl SharingPaths {
    const MOST: usize = 10_000;
    const TOO_MANY: &'static str = "Share at most 10000 items at once";

    pub fn check(paths: &[String]) -> Result<Vec<String>, BrowseError> {
        let unique: BTreeSet<String> = paths.iter().cloned().collect();
        Self::check_count(unique.len())?;
        Ok(unique.into_iter().collect())
    }

    fn check_count(count: usize) -> Result<(), BrowseError> {
        match count {
            0 => Err(BrowseError::BadPath),
            count if count > Self::MOST => Err(BrowseError::Unopened(Self::TOO_MANY.to_string())),
            _ => Ok(()),
        }
    }
}
