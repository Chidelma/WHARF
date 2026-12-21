use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionView {
    pub name: String,
    pub admin: bool,
    pub machine: bool,
    pub can_sign_in: bool,
    pub problem: String,
}
