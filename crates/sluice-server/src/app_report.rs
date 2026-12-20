use serde::Serialize;

use crate::{AppDrive, AppView};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppReport {
    pub address: String,
    pub guarded: bool,
    pub drives: Vec<AppDrive>,
    pub apps: Vec<AppView>,
}
