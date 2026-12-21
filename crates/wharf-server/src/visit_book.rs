use std::net::IpAddr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use axum::http::HeaderMap;

use crate::{PeopleSource, SeenHeader, Visit};

#[derive(Default)]
pub struct VisitBook {
    last: Mutex<Option<Visit>>,
}

impl VisitBook {
    const MOST_HEADERS: usize = 30;

    pub fn note(&self, address: IpAddr, headers: &HeaderMap, at: u64) {
        let seen: Vec<SeenHeader> = headers
            .iter()
            .filter(|(name, _)| PeopleSource::may_name_people(name.as_str()))
            .take(Self::MOST_HEADERS)
            .map(|(name, value)| SeenHeader::of(name, value))
            .collect();
        if !seen.is_empty() {
            *self.locked() = Some(Visit {
                address: address.to_canonical().to_string(),
                at,
                headers: seen,
            });
        }
    }

    pub fn last(&self) -> Option<Visit> {
        self.locked().clone()
    }

    fn locked(&self) -> MutexGuard<'_, Option<Visit>> {
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
