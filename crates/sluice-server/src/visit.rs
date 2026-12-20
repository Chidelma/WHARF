use serde::Serialize;

use crate::SeenHeader;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Visit {
    pub address: String,
    pub at: u64,
    pub headers: Vec<SeenHeader>,
}
