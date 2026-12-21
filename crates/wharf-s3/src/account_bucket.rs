#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountBucket {
    pub name: String,
    pub region: Option<String>,
}
