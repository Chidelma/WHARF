use serde::Serialize;

use crate::AppView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppReport {
    pub address: String,
    pub guarded: bool,
    pub apps: Vec<AppView>,
}
