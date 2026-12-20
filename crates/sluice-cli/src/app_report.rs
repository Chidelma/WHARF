use serde::Deserialize;

use crate::{App, Drive};

#[derive(Debug, Clone, Deserialize)]
pub struct AppReport {
    pub address: String,
    pub port: u16,
    pub drives: Vec<Drive>,
    pub apps: Vec<App>,
}

impl AppReport {
    pub fn app(&self, name: &str) -> Option<&App> {
        self.apps.iter().find(|app| app.name == name)
    }
}
