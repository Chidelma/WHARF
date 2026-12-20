use serde::Deserialize;

use crate::{Person, PersonLimits};

#[derive(Debug, Clone, Deserialize)]
pub struct PeopleReport {
    pub limits: PersonLimits,
    pub people: Vec<Person>,
}
