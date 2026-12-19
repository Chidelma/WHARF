use std::io;

use crate::{DiskImage, FieldReader, ImageFile, TableMap};

pub struct VhdTable;

impl VhdTable {
    const SECTOR_BYTES: u64 = 512;
    const HEADER_AT: usize = 16;
    const SIZE_AT: usize = 48;
    const KIND_AT: usize = 60;
    const FIXED: u32 = 2;
    const GROWING: u32 = 3;
    const HEADER_BYTES: usize = 1024;
    const TABLE_AT: usize = 16;
    const BLOCK_AT: usize = 32;
    const UNUSED: u32 = u32::MAX;
    const ENTRY_BYTES: usize = 4;
    const BITS_PER_BYTE: u64 = 8;

    pub fn read(file: &mut ImageFile) -> io::Result<TableMap> {
        let end = file.size().saturating_sub(Self::SECTOR_BYTES);
        let foot = file.bytes(end, Self::SECTOR_BYTES as usize)?;
        let size = FieldReader::be_u64(&foot, Self::SIZE_AT);
        match FieldReader::be_u32(&foot, Self::KIND_AT) {
            Self::FIXED => TableMap::new(size.min(end), size.max(1), vec![Some(0)]),
            Self::GROWING => Self::growing(file, &foot, size),
            _ => Err(io::Error::other(
                "this disk needs another disk file to open",
            )),
        }
    }

    fn growing(file: &mut ImageFile, foot: &[u8], size: u64) -> io::Result<TableMap> {
        let head = file.bytes(
            FieldReader::be_u64(foot, Self::HEADER_AT),
            Self::HEADER_BYTES,
        )?;
        let block = u64::from(FieldReader::be_u32(&head, Self::BLOCK_AT));
        TableMap::check(size, block)?;
        let table = file.bytes(
            FieldReader::be_u64(&head, Self::TABLE_AT),
            size.div_ceil(block) as usize * Self::ENTRY_BYTES,
        )?;
        let marks = block
            .div_ceil(Self::SECTOR_BYTES * Self::BITS_PER_BYTE)
            .next_multiple_of(Self::SECTOR_BYTES);
        let places = table
            .as_chunks::<{ Self::ENTRY_BYTES }>()
            .0
            .iter()
            .map(|entry| FieldReader::be_u32(entry, 0))
            .map(|entry| {
                (entry != Self::UNUSED).then(|| u64::from(entry) * Self::SECTOR_BYTES + marks)
            })
            .collect();
        TableMap::new(size, block, places)
    }
}
