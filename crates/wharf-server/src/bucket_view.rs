use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BucketView {
    pub id: String,
    pub name: String,
    pub bucket: String,
    pub endpoint: String,
    pub profile: String,
    pub automatic: bool,
}
