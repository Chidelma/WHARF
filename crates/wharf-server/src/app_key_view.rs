use serde::Serialize;

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct AppKeyView {
    pub name: String,
    pub access_key: String,
    pub secret_key: String,
}
