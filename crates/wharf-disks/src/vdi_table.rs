use std::io;

use crate::{DiskImage, FieldReader, ImageFile, TableMap};

pub struct VdiTable;

impl VdiTable {
    const HEADER_BYTES: usize = 512;
    const KIND_AT: usize = 0x4C;
    const TABLE_AT: usize = 0x154;
    const DATA_AT: usize = 0x158;
    const SIZE_AT: usize = 0x170;
    const BLOCK_AT: usize = 0x178;
    const EXTRA_AT: usize = 0x17C;
    const WHOLE_KINDS: std::ops::RangeInclusive<u32> = 1..=2;
    const FIRST_UNUSED: u32 = 0xFFFF_FFFE;
    const ENTRY_BYTES: usize = 4;

    pub fn read(file: &mut ImageFile) -> io::Result<TableMap> {
        let head = file.bytes(0, Self::HEADER_BYTES)?;
        Self::check_whole(FieldReader::le_u32(&head, Self::KIND_AT))?;
        let block = u64::from(FieldReader::le_u32(&head, Self::BLOCK_AT));
        let step = block + u64::from(FieldReader::le_u32(&head, Self::EXTRA_AT));
        let size = FieldReader::le_u64(&head, Self::SIZE_AT);
        TableMap::check(size, block)?;
        let data = u64::from(FieldReader::le_u32(&head, Self::DATA_AT));
        let table = file.bytes(
            FieldReader::le_u32(&head, Self::TABLE_AT).into(),
            size.div_ceil(block) as usize * Self::ENTRY_BYTES,
        )?;
        let places = table
            .as_chunks::<{ Self::ENTRY_BYTES }>()
            .0
            .iter()
            .map(|entry| FieldReader::le_u32(entry, 0))
            .map(|entry| (entry < Self::FIRST_UNUSED).then(|| data + u64::from(entry) * step))
            .collect();
        TableMap::new(size, block, places)
    }

    fn check_whole(kind: u32) -> io::Result<()> {
        match Self::WHOLE_KINDS.contains(&kind) {
            true => Ok(()),
            false => Err(io::Error::other(
                "this disk needs another disk file to open",
            )),
        }
    }
}
