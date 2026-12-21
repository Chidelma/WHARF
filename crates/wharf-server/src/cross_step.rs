#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossStep {
    pub source: String,
    pub target: String,
    pub size: u64,
}
