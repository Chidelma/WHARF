use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::{AccountError, App, Group};

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppBook {
    #[serde(default)]
    pub apps: Vec<App>,
    #[serde(default)]
    pub groups: Vec<Group>,
}

impl AppBook {
    pub fn app(&self, name: &str) -> Option<&App> {
        self.apps.iter().find(|app| app.name == name)
    }

    pub fn with_key(&self, access_key: &str) -> Option<&App> {
        self.apps.iter().find(|app| app.access_key == access_key)
    }

    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.name == name)
    }

    pub fn admits(&self, app: &App, address: IpAddr, port: u16) -> bool {
        app.groups
            .iter()
            .filter_map(|name| self.group(name))
            .any(|group| group.admits(address, port))
    }

    pub fn users_of(&self, group: &str) -> Vec<String> {
        self.apps
            .iter()
            .filter(|app| app.groups.iter().any(|name| name == group))
            .map(|app| app.name.clone())
            .collect()
    }

    pub fn known_groups(&self, names: &[String]) -> Result<Vec<String>, AccountError> {
        let mut known = names.to_vec();
        known.sort();
        known.dedup();
        match known.iter().find(|name| self.group(name).is_none()) {
            Some(name) => Err(AccountError::NoSuchGroup(name.clone())),
            None => Ok(known),
        }
    }

    pub fn change(&mut self, name: &str, change: &dyn Fn(&mut App)) -> Result<(), AccountError> {
        self.apps
            .iter_mut()
            .find(|app| app.name == name)
            .map(change)
            .ok_or(AccountError::NoSuchApp)
    }
}
