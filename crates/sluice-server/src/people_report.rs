use serde::Serialize;

use crate::PersonView;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PeopleReport {
    pub vaults_folder: String,
    pub shared_folder: String,
    pub vaults_connected: bool,
    pub people: Vec<PersonView>,
}
