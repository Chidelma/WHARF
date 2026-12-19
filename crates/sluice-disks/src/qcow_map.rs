use std::io;

use crate::{BlockMap, BlockPlace, DiskBlock, DiskImage, FieldReader, ImageFile, Packing};

pub struct QcowMap {
    size: u64,
    cluster_bits: u32,
    first_table: u64,
    packing: Packing,
}

impl QcowMap {
    const HEADER_BYTES: usize = 112;
    const VERSION_AT: usize = 4;
    const PARENT_AT: usize = 8;
    const CLUSTER_BITS_AT: usize = 20;
    const SIZE_AT: usize = 24;
    const LOCK_AT: usize = 32;
    const FIRST_TABLE_AT: usize = 40;
    const FEATURES_AT: usize = 72;
    const PACKING_AT: usize = 104;
    const NEW_VERSION: u32 = 3;
    const PACKING_FEATURE: u64 = 1 << 3;
    const UNKNOWN_FEATURES: u64 = !0b1011;
    const CLUSTER_BITS: std::ops::RangeInclusive<u32> = 9..=21;
    const ENTRY_BITS: u32 = 3;
    const ENTRY_BYTES: usize = 8;
    const PLACE_MASK: u64 = 0x00FF_FFFF_FFFF_FE00;
    const PACKED: u64 = 1 << 62;
    const ZEROS: u64 = 1;
    const SECTOR_BITS: u32 = 9;
    const SECTOR_BYTES: u64 = 512;

    pub fn read(file: &mut ImageFile) -> io::Result<Self> {
        let head = file.bytes(0, Self::HEADER_BYTES)?;
        let features = Self::features(&head);
        let cluster_bits = FieldReader::be_u32(&head, Self::CLUSTER_BITS_AT);
        Self::check(
            FieldReader::be_u64(&head, Self::PARENT_AT) == 0,
            "this disk needs another disk file to open",
        )?;
        Self::check(
            FieldReader::be_u32(&head, Self::LOCK_AT) == 0,
            "this disk is locked with a password",
        )?;
        Self::check(
            features & Self::UNKNOWN_FEATURES == 0 && Self::CLUSTER_BITS.contains(&cluster_bits),
            "this kind of qcow2 disk is not supported",
        )?;
        let zstd = features & Self::PACKING_FEATURE != 0 && head[Self::PACKING_AT] != 0;
        Ok(Self {
            size: FieldReader::be_u64(&head, Self::SIZE_AT),
            cluster_bits,
            first_table: FieldReader::be_u64(&head, Self::FIRST_TABLE_AT),
            packing: [Packing::Deflate, Packing::Zstd][usize::from(zstd)],
        })
    }

    fn features(head: &[u8]) -> u64 {
        match FieldReader::be_u32(head, Self::VERSION_AT) >= Self::NEW_VERSION {
            true => FieldReader::be_u64(head, Self::FEATURES_AT),
            false => 0,
        }
    }

    fn check(good: bool, message: &str) -> io::Result<()> {
        match good {
            true => Ok(()),
            false => Err(io::Error::other(message.to_string())),
        }
    }

    fn entry(file: &mut ImageFile, table: u64, number: u64) -> io::Result<u64> {
        let at = table.saturating_add(number << Self::ENTRY_BITS);
        Ok(FieldReader::be_u64(&file.bytes(at, Self::ENTRY_BYTES)?, 0))
    }

    fn cluster_entry(&self, file: &mut ImageFile, cluster: u64) -> io::Result<u64> {
        let table_bits = self.cluster_bits - Self::ENTRY_BITS;
        let table = Self::entry(file, self.first_table, cluster >> table_bits)?;
        match table & Self::PLACE_MASK {
            0 => Ok(0),
            place => Self::entry(file, place, cluster & ((1 << table_bits) - 1)),
        }
    }

    fn place(&self, entry: u64) -> BlockPlace {
        let place = entry & Self::PLACE_MASK;
        match (
            entry & Self::PACKED != 0,
            place == 0 || entry & Self::ZEROS != 0,
        ) {
            (true, _) => self.packed(entry),
            (false, true) => BlockPlace::Zeros,
            (false, false) => BlockPlace::Stored(place),
        }
    }

    fn packed(&self, entry: u64) -> BlockPlace {
        let offset_bits = Self::PACKED.trailing_zeros() - (self.cluster_bits - u8::BITS);
        let offset = entry & ((1 << offset_bits) - 1);
        let sectors = ((entry & (Self::PACKED - 1)) >> offset_bits) + 1;
        BlockPlace::Packed {
            offset,
            length: (sectors << Self::SECTOR_BITS) - offset % Self::SECTOR_BYTES,
            packing: self.packing,
        }
    }
}

impl BlockMap for QcowMap {
    fn size(&self) -> u64 {
        self.size
    }

    fn block(&mut self, file: &mut ImageFile, offset: u64) -> io::Result<DiskBlock> {
        let cluster = offset >> self.cluster_bits;
        let entry = self.cluster_entry(file, cluster)?;
        Ok(DiskBlock {
            start: cluster << self.cluster_bits,
            length: 1 << self.cluster_bits,
            place: self.place(entry),
        })
    }
}
