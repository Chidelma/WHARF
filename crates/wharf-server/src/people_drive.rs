use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeopleDrive {
    pub id: String,
    pub name: String,
    pub path: String,
    pub open: bool,
    pub connected: bool,
    pub writable: bool,
    pub group: String,
}
