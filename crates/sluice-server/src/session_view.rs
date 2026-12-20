use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionView {
    pub name: String,
    pub admin: bool,
    pub vaults_ready: bool,
    pub network: bool,
    pub problem: String,
}
