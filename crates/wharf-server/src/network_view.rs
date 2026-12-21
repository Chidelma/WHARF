use serde::Serialize;

use crate::{PeopleSource, Visit};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NetworkView {
    pub people_from: Option<PeopleSource>,
    pub last_visit: Option<Visit>,
}
