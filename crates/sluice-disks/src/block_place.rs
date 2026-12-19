use crate::Packing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockPlace {
    Zeros,
    Stored(u64),
    Packed {
        offset: u64,
        length: u64,
        packing: Packing,
    },
}
