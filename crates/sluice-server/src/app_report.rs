use serde::Serialize;

use crate::{AppDrive, AppView, GroupView};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppReport {
    pub address: String,
    pub port: u16,
    pub guarded: bool,
    pub drives: Vec<AppDrive>,
    pub groups: Vec<GroupView>,
    pub apps: Vec<AppView>,
}
