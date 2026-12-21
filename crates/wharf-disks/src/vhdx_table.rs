use std::io;

use crate::{DiskImage, FieldReader, ImageFile, TableMap};

pub struct VhdxTable;

impl VhdxTable {
    const HEADERS_AT: [u64; 2] = [64 * 1024, 128 * 1024];
    const HEADER_BYTES: usize = 4096;
    const HEADER_MARK: &'static [u8] = b"head";
    const SEQUENCE_AT: usize = 8;
    const LOG_AT: std::ops::Range<usize> = 48..64;
    const REGIONS_AT: u64 = 192 * 1024;
    const LIST_BYTES: usize = 64 * 1024;
    const REGION_ENTRIES_AT: usize = 16;
    const METADATA_ENTRIES_AT: usize = 32;
    const ENTRY_BYTES: usize = 32;
    const NAME_BYTES: usize = 16;
    const REGION_OFFSET_AT: usize = 16;
    const ITEM_OFFSET_AT: usize = 16;
    const TABLE_NAME: &'static [u8] = &[
        0x66, 0x77, 0xC2, 0x2D, 0x23, 0xF6, 0x00, 0x42, 0x9D, 0x64, 0x11, 0x5E, 0x9B, 0xFD, 0x4A,
        0x08,
    ];
    const METADATA_NAME: &'static [u8] = &[
        0x06, 0xA2, 0x7C, 0x8B, 0x90, 0x47, 0x9A, 0x4B, 0xB8, 0xFE, 0x57, 0x5F, 0x05, 0x0F, 0x88,
        0x6E,
    ];
    const BLOCK_NAME: &'static [u8] = &[
        0x37, 0x67, 0xA1, 0xCA, 0x36, 0xFA, 0x43, 0x4D, 0xB3, 0xB6, 0x33, 0xF0, 0xAA, 0x44, 0xE7,
        0x6B,
    ];
    const SIZE_NAME: &'static [u8] = &[
        0x24, 0x42, 0xA5, 0x2F, 0x1B, 0xCD, 0x76, 0x48, 0xB2, 0x11, 0x5D, 0xBE, 0xD8, 0x3B, 0xF4,
        0xB8,
    ];
    const SECTOR_NAME: &'static [u8] = &[
        0x1D, 0xBF, 0x41, 0x81, 0x6F, 0xA9, 0x09, 0x47, 0xBA, 0x47, 0xF2, 0x33, 0xA8, 0xFA, 0xAB,
        0x5F,
    ];
    const HAS_PARENT: u32 = 2;
    const FLAGS_AT: usize = 4;
    const VALUE_BYTES: usize = 8;
    const SECTORS_PER_MARKS: u64 = 1 << 23;
    const PRESENT_STATES: std::ops::RangeInclusive<u64> = 6..=7;
    const STATE_MASK: u64 = 7;
    const PLACE_MASK: u64 = !0xF_FFFF;
    const TABLE_ENTRY_BYTES: usize = 8;

    pub fn read(file: &mut ImageFile) -> io::Result<TableMap> {
        Self::check_closed(file)?;
        let regions = file.bytes(Self::REGIONS_AT, Self::LIST_BYTES)?;
        let regions = &regions[Self::REGION_ENTRIES_AT..];
        let table_at = Self::place(regions, Self::TABLE_NAME)?;
        let metadata_at = Self::place(regions, Self::METADATA_NAME)?;
        let metadata = file.bytes(metadata_at, Self::LIST_BYTES)?;
        let items = &metadata[Self::METADATA_ENTRIES_AT..];
        let block = Self::item(file, (metadata_at, items), Self::BLOCK_NAME)?;
        Self::check_whole(FieldReader::le_u32(&block, Self::FLAGS_AT))?;
        let block = u64::from(FieldReader::le_u32(&block, 0));
        let size = Self::item(file, (metadata_at, items), Self::SIZE_NAME)?;
        let size = FieldReader::le_u64(&size, 0);
        let sector = Self::item(file, (metadata_at, items), Self::SECTOR_NAME)?;
        let sector = u64::from(FieldReader::le_u32(&sector, 0));
        TableMap::check(size, block)?;
        let group = Self::SECTORS_PER_MARKS * sector / block;
        Self::table(file, table_at, (size, block, group))
    }

    fn table(file: &mut ImageFile, at: u64, shape: (u64, u64, u64)) -> io::Result<TableMap> {
        let (size, block, group) = shape;
        TableMap::check(1, group)?;
        let blocks = size.div_ceil(block);
        let entries = (blocks + blocks / group) as usize;
        let bytes = file.bytes(at, entries * Self::TABLE_ENTRY_BYTES)?;
        let places = (0..blocks)
            .map(|number| (number + number / group) as usize * Self::TABLE_ENTRY_BYTES)
            .map(|position| FieldReader::le_u64(&bytes, position))
            .map(|entry| {
                Self::PRESENT_STATES
                    .contains(&(entry & Self::STATE_MASK))
                    .then_some(entry & Self::PLACE_MASK)
            })
            .collect();
        TableMap::new(size, block, places)
    }

    fn check_closed(file: &mut ImageFile) -> io::Result<()> {
        let headers = Self::HEADERS_AT
            .into_iter()
            .map(|at| file.bytes(at, Self::HEADER_BYTES))
            .collect::<io::Result<Vec<_>>>()?;
        let current = headers
            .iter()
            .filter(|header| header.starts_with(Self::HEADER_MARK))
            .max_by_key(|header| FieldReader::le_u64(header, Self::SEQUENCE_AT));
        match current.is_some_and(|header| header[Self::LOG_AT].iter().all(|byte| *byte == 0)) {
            true => Ok(()),
            false => Err(io::Error::other(
                "this disk was not closed cleanly, or a virtual machine uses it now",
            )),
        }
    }

    fn check_whole(flags: u32) -> io::Result<()> {
        match flags & Self::HAS_PARENT {
            0 => Ok(()),
            _ => Err(io::Error::other(
                "this disk needs another disk file to open",
            )),
        }
    }

    fn entry<'a>(entries: &'a [u8], name: &[u8]) -> io::Result<&'a [u8]> {
        entries
            .as_chunks::<{ Self::ENTRY_BYTES }>()
            .0
            .iter()
            .find(|entry| &entry[..Self::NAME_BYTES] == name)
            .map(|entry| &entry[..])
            .ok_or(io::Error::other("a part of this disk is missing"))
    }

    fn place(regions: &[u8], name: &[u8]) -> io::Result<u64> {
        let entry = Self::entry(regions, name)?;
        Ok(FieldReader::le_u64(entry, Self::REGION_OFFSET_AT))
    }

    fn item(file: &mut ImageFile, metadata: (u64, &[u8]), name: &[u8]) -> io::Result<Vec<u8>> {
        let (start, items) = metadata;
        let entry = Self::entry(items, name)?;
        let offset = u64::from(FieldReader::le_u32(entry, Self::ITEM_OFFSET_AT));
        file.bytes(start + offset, Self::VALUE_BYTES)
    }
}
