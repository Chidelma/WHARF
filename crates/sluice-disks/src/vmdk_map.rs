use std::io;

use crate::{BlockMap, BlockPlace, DiskBlock, DiskImage, FieldReader, ImageFile, Packing};

pub struct VmdkMap {
    size: u64,
    grain_bytes: u64,
    grains_per_table: u64,
    tables: u64,
    packed: bool,
}

impl VmdkMap {
    const SECTOR_BYTES: u64 = 512;
    const FOOT_BYTES: u64 = 1024;
    const FLAGS_AT: usize = 8;
    const SIZE_AT: usize = 12;
    const GRAIN_AT: usize = 20;
    const TEXT_AT: usize = 28;
    const TEXT_LENGTH_AT: usize = 36;
    const GRAINS_PER_TABLE_AT: usize = 44;
    const TABLES_AT: usize = 56;
    const TABLES_AT_END: u64 = u64::MAX;
    const PACKED: u32 = 1 << 16;
    const ENTRY_BYTES: u64 = 4;
    const FIRST_PLACE: u32 = 2;
    const PACKED_HEAD_BYTES: u64 = 12;
    const PACKED_LENGTH_AT: usize = 8;
    const LONGEST_TEXT: u64 = 1024 * 1024;
    const NO_PARENT: &'static str = "parentCID=ffffffff";

    pub fn read(file: &mut ImageFile) -> io::Result<Self> {
        let head = Self::header(file)?;
        Self::check_whole(file, &head)?;
        let map = Self {
            size: FieldReader::le_u64(&head, Self::SIZE_AT).saturating_mul(Self::SECTOR_BYTES),
            grain_bytes: FieldReader::le_u64(&head, Self::GRAIN_AT)
                .saturating_mul(Self::SECTOR_BYTES),
            grains_per_table: FieldReader::le_u32(&head, Self::GRAINS_PER_TABLE_AT).into(),
            tables: FieldReader::le_u64(&head, Self::TABLES_AT).saturating_mul(Self::SECTOR_BYTES),
            packed: FieldReader::le_u32(&head, Self::FLAGS_AT) & Self::PACKED != 0,
        };
        Self::check(
            map.grain_bytes > 0 && map.grains_per_table > 0,
            "the block table of this disk is damaged",
        )?;
        Ok(map)
    }

    fn header(file: &mut ImageFile) -> io::Result<Vec<u8>> {
        let head = file.bytes(0, Self::SECTOR_BYTES as usize)?;
        match FieldReader::le_u64(&head, Self::TABLES_AT) == Self::TABLES_AT_END {
            true => file.bytes(
                file.size().saturating_sub(Self::FOOT_BYTES),
                Self::SECTOR_BYTES as usize,
            ),
            false => Ok(head),
        }
    }

    fn check_whole(file: &mut ImageFile, head: &[u8]) -> io::Result<()> {
        let start = FieldReader::le_u64(head, Self::TEXT_AT).saturating_mul(Self::SECTOR_BYTES);
        let length =
            FieldReader::le_u64(head, Self::TEXT_LENGTH_AT).saturating_mul(Self::SECTOR_BYTES);
        let text = file.bytes(start, length.min(Self::LONGEST_TEXT) as usize)?;
        let text = String::from_utf8_lossy(&text).to_lowercase();
        Self::check(
            length == 0 || text.contains(&Self::NO_PARENT.to_lowercase()),
            "this disk needs another disk file to open",
        )
    }

    fn check(good: bool, message: &str) -> io::Result<()> {
        match good {
            true => Ok(()),
            false => Err(io::Error::other(message.to_string())),
        }
    }

    fn entry(file: &mut ImageFile, table: u64, number: u64) -> io::Result<u32> {
        let at = table.saturating_add(number.saturating_mul(Self::ENTRY_BYTES));
        Ok(FieldReader::le_u32(
            &file.bytes(at, Self::ENTRY_BYTES as usize)?,
            0,
        ))
    }

    fn grain_entry(&self, file: &mut ImageFile, grain: u64) -> io::Result<u32> {
        match Self::entry(file, self.tables, grain / self.grains_per_table)? {
            0 => Ok(0),
            table => Self::entry(
                file,
                u64::from(table) * Self::SECTOR_BYTES,
                grain % self.grains_per_table,
            ),
        }
    }

    fn place(&self, file: &mut ImageFile, entry: u32) -> io::Result<BlockPlace> {
        let offset = u64::from(entry) * Self::SECTOR_BYTES;
        match (entry < Self::FIRST_PLACE, self.packed) {
            (true, _) => Ok(BlockPlace::Zeros),
            (false, false) => Ok(BlockPlace::Stored(offset)),
            (false, true) => Self::packed_place(file, offset),
        }
    }

    fn packed_place(file: &mut ImageFile, offset: u64) -> io::Result<BlockPlace> {
        let head = file.bytes(offset, Self::PACKED_HEAD_BYTES as usize)?;
        Ok(BlockPlace::Packed {
            offset: offset + Self::PACKED_HEAD_BYTES,
            length: FieldReader::le_u32(&head, Self::PACKED_LENGTH_AT).into(),
            packing: Packing::Zlib,
        })
    }
}

impl BlockMap for VmdkMap {
    fn size(&self) -> u64 {
        self.size
    }

    fn block(&mut self, file: &mut ImageFile, offset: u64) -> io::Result<DiskBlock> {
        let grain = offset / self.grain_bytes;
        let entry = self.grain_entry(file, grain)?;
        Ok(DiskBlock {
            start: grain * self.grain_bytes,
            length: self.grain_bytes,
            place: self.place(file, entry)?,
        })
    }
}
