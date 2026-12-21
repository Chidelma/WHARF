use serde::Serialize;

use crate::ProfileProblem;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsView {
    pub local: bool,
    pub profiles: Vec<String>,
    pub credentials_file: String,
    pub problems: Vec<ProfileProblem>,
}
