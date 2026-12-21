use crate::ItemPath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferStep {
    pub source: ItemPath,
    pub name: String,
    pub replaces: bool,
}
