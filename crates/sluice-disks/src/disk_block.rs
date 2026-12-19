use crate::BlockPlace;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskBlock {
    pub start: u64,
    pub length: u64,
    pub place: BlockPlace,
}
