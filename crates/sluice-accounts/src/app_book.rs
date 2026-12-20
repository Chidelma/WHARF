use serde::{Deserialize, Serialize};

use crate::{AccountError, App};

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppBook {
    #[serde(default)]
    pub apps: Vec<App>,
}

impl AppBook {
    pub fn app(&self, name: &str) -> Option<&App> {
        self.apps.iter().find(|app| app.name == name)
    }

    pub fn with_key(&self, access_key: &str) -> Option<&App> {
        self.apps.iter().find(|app| app.access_key == access_key)
    }

    pub fn change(&mut self, name: &str, change: &dyn Fn(&mut App)) -> Result<(), AccountError> {
        self.apps
            .iter_mut()
            .find(|app| app.name == name)
            .map(change)
            .ok_or(AccountError::NoSuchApp)
    }
}
