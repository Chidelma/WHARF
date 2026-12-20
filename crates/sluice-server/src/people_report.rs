use serde::Serialize;

use crate::{PeopleDrive, PeopleLimits, PersonView};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeopleReport {
    pub drives: Vec<PeopleDrive>,
    pub limits: PeopleLimits,
    pub people: Vec<PersonView>,
}
