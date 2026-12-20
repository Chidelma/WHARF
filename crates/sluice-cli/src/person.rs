use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub admin: bool,
    pub network: bool,
}
