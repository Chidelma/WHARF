use serde::Serialize;

use crate::{AppDrive, AppView};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppReport {
    pub address: String,
    pub port: u16,
    pub guarded: bool,
    pub drives: Vec<AppDrive>,
    pub apps: Vec<AppView>,
}
