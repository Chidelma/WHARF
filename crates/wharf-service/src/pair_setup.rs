#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PairSetup {
    pub name: String,
    pub drive: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub profile: String,
}
