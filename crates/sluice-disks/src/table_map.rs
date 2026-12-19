use std::io;

use crate::{BlockMap, BlockPlace, DiskBlock, ImageFile};

pub struct TableMap {
    size: u64,
    block_bytes: u64,
    places: Vec<Option<u64>>,
}

impl TableMap {
    const MOST_PLACES: u64 = 16 * 1024 * 1024;

    pub fn new(size: u64, block_bytes: u64, places: Vec<Option<u64>>) -> io::Result<Self> {
        Self::check(size, block_bytes)?;
        Ok(Self {
            size,
            block_bytes,
            places,
        })
    }

    pub fn check(size: u64, block_bytes: u64) -> io::Result<()> {
        match block_bytes > 0 && size / block_bytes.max(1) < Self::MOST_PLACES {
            true => Ok(()),
            false => Err(io::Error::other("the block table of this disk is damaged")),
        }
    }
}

impl BlockMap for TableMap {
    fn size(&self) -> u64 {
        self.size
    }

    fn block(&mut self, _file: &mut ImageFile, offset: u64) -> io::Result<DiskBlock> {
        let number = offset / self.block_bytes;
        let place = self.places.get(number as usize).copied().flatten();
        Ok(DiskBlock {
            start: number * self.block_bytes,
            length: self.block_bytes,
            place: place.map_or(BlockPlace::Zeros, BlockPlace::Stored),
        })
    }
}
