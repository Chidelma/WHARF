use std::io;

use crate::{DiskImage, FieldReader, ImageFile, TableMap};

pub struct SparseTable;

impl SparseTable {
    const NODE_BYTES: u64 = 4096;
    const SECTOR_BYTES: u64 = 512;
    const BAND_SECTORS_AT: usize = 8;
    const TOTAL_SECTORS_AT: usize = 28;
    const FIRST_NODE: (usize, usize) = (20, 64);
    const NEXT_NODE: (usize, usize) = (12, 56);
    const ENTRY_BYTES: usize = 4;

    pub fn read(file: &mut ImageFile) -> io::Result<TableMap> {
        let head = file.bytes(0, Self::NODE_BYTES as usize)?;
        let band =
            u64::from(FieldReader::be_u32(&head, Self::BAND_SECTORS_AT)) * Self::SECTOR_BYTES;
        let size =
            FieldReader::be_u64(&head, Self::TOTAL_SECTORS_AT).saturating_mul(Self::SECTOR_BYTES);
        TableMap::check(size, band)?;
        let mut places = vec![None; size.div_ceil(band) as usize];
        let (next_at, entries_at) = Self::FIRST_NODE;
        Self::add_node(&mut places, (0, &head[entries_at..]), band);
        Self::add_nodes(file, &mut places, FieldReader::be_u64(&head, next_at), band)?;
        TableMap::new(size, band, places)
    }

    fn add_nodes(
        file: &mut ImageFile,
        places: &mut [Option<u64>],
        first: u64,
        band: u64,
    ) -> io::Result<()> {
        let (next_at, entries_at) = Self::NEXT_NODE;
        let mut node = first;
        while node != 0 {
            let bytes = file.bytes(node, Self::NODE_BYTES as usize)?;
            Self::add_node(places, (node, &bytes[entries_at..]), band);
            node = Self::after(node, FieldReader::be_u64(&bytes, next_at))?;
        }
        Ok(())
    }

    fn after(node: u64, next: u64) -> io::Result<u64> {
        match next == 0 || next > node {
            true => Ok(next),
            false => Err(io::Error::other("the block table of this disk is damaged")),
        }
    }

    fn add_node(places: &mut [Option<u64>], node: (u64, &[u8]), band: u64) {
        let (start, entries) = node;
        entries
            .as_chunks::<{ Self::ENTRY_BYTES }>()
            .0
            .iter()
            .map(|entry| FieldReader::be_u32(entry, 0) as usize)
            .enumerate()
            .filter(|(_, number)| *number > 0)
            .for_each(|(position, number)| {
                let place = start + Self::NODE_BYTES + position as u64 * band;
                places
                    .get_mut(number - 1)
                    .into_iter()
                    .for_each(|slot| *slot = Some(place));
            });
    }
}
