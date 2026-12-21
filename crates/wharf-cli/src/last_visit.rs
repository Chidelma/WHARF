use serde::Deserialize;

use crate::SeenHeader;

#[derive(Debug, Clone, Deserialize)]
pub struct LastVisit {
    pub address: String,
    pub headers: Vec<SeenHeader>,
}
