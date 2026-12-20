use serde::Serialize;

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct NewKeyView {
    pub name: String,
    pub key: String,
}
