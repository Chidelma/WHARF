#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WantedKey {
    pub name: String,
    pub prefix: String,
    pub read_only: bool,
}
