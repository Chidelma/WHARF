use std::sync::Arc;

use crate::{BrowseError, PeopleLimits, SizeText, SpaceBook, SpaceHold, Spot};

#[derive(Clone)]
pub struct SpaceRule {
    limits: PeopleLimits,
    book: Arc<SpaceBook>,
}

impl SpaceRule {
    pub fn new(limits: PeopleLimits, book: Arc<SpaceBook>) -> Self {
        Self { limits, book }
    }

    pub fn check_file(&self, spot: &Spot, bytes: u64) -> Result<(), BrowseError> {
        self.limits
            .file_bytes
            .filter(|limit| spot.counted && bytes > *limit)
            .map_or(Ok(()), |limit| {
                Err(BrowseError::TooLarge {
                    size: SizeText::of(bytes),
                    limit: SizeText::of(limit),
                })
            })
    }

    pub fn hold(&self, spot: &Spot, bytes: u64) -> Result<Option<SpaceHold>, BrowseError> {
        self.limits
            .person_bytes
            .filter(|_| spot.counted)
            .map(|limit| self.book.hold(&spot.root, bytes, limit))
            .transpose()
    }

    pub fn count_again(&self, spot: &Spot) {
        self.limits
            .person_bytes
            .filter(|_| spot.counted)
            .iter()
            .for_each(|_| self.book.count_again(&spot.root));
    }

    pub fn used(&self, spot: &Spot) -> Option<u64> {
        self.limits.person_bytes.map(|_| self.book.used(&spot.root))
    }

    pub fn limits(&self) -> PeopleLimits {
        self.limits
    }
}
