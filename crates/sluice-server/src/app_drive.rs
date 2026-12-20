use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppDrive {
    pub id: String,
    pub name: String,
}
