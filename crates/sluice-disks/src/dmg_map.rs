use std::io;

use udif::reader::DmgReaderOptions;
use udif::{BlockType, DmgReader, PartitionEntry};

use crate::{BlockMap, BlockPlace, DiskBlock, DiskReader, ImageFile, Packing};

pub struct DmgMap {
    size: u64,
    blocks: Vec<DiskBlock>,
}

impl DmgMap {
    const SECTOR_BYTES: u64 = 512;

    pub fn read(reader: DiskReader) -> io::Result<Self> {
        let options = DmgReaderOptions {
            verify_checksums: false,
            ..DmgReaderOptions::default()
        };
        let dmg = DmgReader::with_options(reader, options).map_err(io::Error::other)?;
        let data = dmg.koly().data_fork_offset;
        let mut blocks = Vec::new();
        dmg.partitions()
            .iter()
            .try_for_each(|part| Self::add_part(&mut blocks, part, data))?;
        blocks.sort_by_key(|block| block.start);
        let size = blocks.last().map_or(0, |block| block.start + block.length);
        Ok(Self { size, blocks })
    }

    fn add_part(blocks: &mut Vec<DiskBlock>, part: &PartitionEntry, data: u64) -> io::Result<()> {
        let first = part.block_map.first_sector;
        for run in &part.block_map.block_runs {
            let place = Self::place(
                run.block_type,
                data.saturating_add(run.compressed_offset),
                run.compressed_length,
            )?;
            let start = first.saturating_add(run.sector_number);
            blocks.extend(place.map(|place| DiskBlock {
                start: start.saturating_mul(Self::SECTOR_BYTES),
                length: run.sector_count.saturating_mul(Self::SECTOR_BYTES),
                place,
            }));
        }
        Ok(())
    }

    fn place(kind: BlockType, offset: u64, length: u64) -> io::Result<Option<BlockPlace>> {
        let packed = |packing| {
            Ok(Some(BlockPlace::Packed {
                offset,
                length,
                packing,
            }))
        };
        match kind {
            BlockType::ZeroFill | BlockType::Ignore => Ok(Some(BlockPlace::Zeros)),
            BlockType::Raw => Ok(Some(BlockPlace::Stored(offset))),
            BlockType::Zlib => packed(Packing::Zlib),
            BlockType::Bzip2 => packed(Packing::Bzip2),
            BlockType::Lzfse => packed(Packing::Lzfse),
            BlockType::Xz => packed(Packing::Xz),
            BlockType::Comment | BlockType::End => Ok(None),
            _ => Err(io::Error::other(
                "this old kind of disk image is not supported",
            )),
        }
    }

    fn between(&self, position: usize, offset: u64) -> DiskBlock {
        let next = self.blocks.get(position);
        DiskBlock {
            start: offset,
            length: next.map_or(self.size, |block| block.start) - offset,
            place: BlockPlace::Zeros,
        }
    }
}

impl BlockMap for DmgMap {
    fn size(&self) -> u64 {
        self.size
    }

    fn block(&mut self, _file: &mut ImageFile, offset: u64) -> io::Result<DiskBlock> {
        let position = self.blocks.partition_point(|block| block.start <= offset);
        let found = position
            .checked_sub(1)
            .map(|position| self.blocks[position])
            .filter(|block| offset < block.start + block.length);
        Ok(found.unwrap_or_else(|| self.between(position, offset)))
    }
}
