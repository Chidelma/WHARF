use serde::Deserialize;

use crate::{LastVisit, NetworkSource};

#[derive(Debug, Clone, Deserialize)]
pub struct NetworkReport {
    pub people_from: Option<NetworkSource>,
    pub last_visit: Option<LastVisit>,
}
