use serde::Deserialize;

use crate::{App, Drive, Group};

#[derive(Debug, Clone, Deserialize)]
pub struct AppReport {
    pub address: String,
    pub port: u16,
    pub drives: Vec<Drive>,
    pub groups: Vec<Group>,
    pub apps: Vec<App>,
}

impl AppReport {
    pub fn app(&self, name: &str) -> Option<&App> {
        self.apps.iter().find(|app| app.name == name)
    }

    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.name == name)
    }
}
