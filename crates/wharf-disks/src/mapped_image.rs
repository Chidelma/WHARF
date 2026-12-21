use std::io;
use std::sync::Arc;

use crate::{
    BlockMap, BlockPlace, DiskBlock, DiskImage, ImageFile, Packing, RecentBlocks, Unpacker,
};

pub struct MappedImage {
    file: ImageFile,
    map: Box<dyn BlockMap>,
    unpacked: RecentBlocks,
}

impl MappedImage {
    const UNPACKED_BLOCKS: usize = 32;
    const LARGEST_BLOCK: u64 = 64 * 1024 * 1024;

    pub fn new(file: ImageFile, map: Box<dyn BlockMap>) -> Self {
        Self {
            file,
            map,
            unpacked: RecentBlocks::new(Self::UNPACKED_BLOCKS),
        }
    }

    fn read_block(&mut self, block: DiskBlock, offset: u64, out: &mut [u8]) -> io::Result<usize> {
        let within = offset - block.start;
        let count = usize::try_from(block.length - within)
            .unwrap_or(usize::MAX)
            .min(out.len());
        let out = &mut out[..count];
        match block.place {
            BlockPlace::Zeros => Self::zeros(out),
            BlockPlace::Stored(at) => self.file.read_at(at + within, out),
            BlockPlace::Packed {
                offset,
                length,
                packing,
            } => {
                let bytes = self.block_bytes((offset, length), packing, block.length)?;
                Self::copy_out(&bytes, within as usize, out)
            }
        }
    }

    fn zeros(out: &mut [u8]) -> io::Result<usize> {
        out.fill(0);
        Ok(out.len())
    }

    fn copy_out(bytes: &[u8], start: usize, out: &mut [u8]) -> io::Result<usize> {
        let rest = bytes.get(start..).unwrap_or_default();
        let count = rest.len().min(out.len());
        out[..count].copy_from_slice(&rest[..count]);
        out[count..].fill(0);
        Ok(out.len())
    }

    fn block_bytes(
        &mut self,
        packed: (u64, u64),
        packing: Packing,
        length: u64,
    ) -> io::Result<Arc<Vec<u8>>> {
        match self.unpacked.find(packed.0) {
            Some(bytes) => Ok(bytes),
            None => self.unpack(packed, packing, length),
        }
    }

    fn unpack(
        &mut self,
        packed: (u64, u64),
        packing: Packing,
        length: u64,
    ) -> io::Result<Arc<Vec<u8>>> {
        let (offset, packed_length) = packed;
        Self::check_size(packed_length.max(length))?;
        let rest = self.file.size().saturating_sub(offset);
        let bytes = self.file.bytes(offset, packed_length.min(rest) as usize)?;
        let unpacked = Unpacker::unpack(packing, &bytes, length)?;
        Ok(self.unpacked.keep(offset, unpacked))
    }

    fn check_size(length: u64) -> io::Result<()> {
        match length > Self::LARGEST_BLOCK {
            true => Err(io::Error::other("a block in this disk is too large")),
            false => Ok(()),
        }
    }
}

impl DiskImage for MappedImage {
    fn size(&self) -> u64 {
        self.map.size()
    }

    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> io::Result<usize> {
        let block = self.map.block(&mut self.file, offset)?;
        self.read_block(block, offset, out)
    }
}
