use hadris_io::StdIo;
use hadris_part::PartitionKind;
use hadris_part::gpt::types;
use hadris_storage::sync::StreamDevice;
use hadris_storage::{BlockSize, ReadOnly};

use crate::{DiskReader, FieldReader};

pub struct PartFinder;

impl PartFinder {
    const BLOCK_SIZES: [u32; 2] = [512, 4096];
    const HIDDEN: [PartitionKind; 3] = [
        PartitionKind::Gpt(types::EFI_SYSTEM),
        PartitionKind::Gpt(types::MICROSOFT_RESERVED),
        PartitionKind::Gpt(types::WINDOWS_RECOVERY),
    ];
    const APPLE_BLOCK: u64 = 512;
    const APPLE_MARK: &'static [u8] = b"PM";
    const APPLE_COUNT_AT: usize = 4;
    const APPLE_START_AT: usize = 8;
    const APPLE_LENGTH_AT: usize = 12;
    const MOST_APPLE_PARTS: u64 = 128;

    pub fn find(disk: &DiskReader) -> Vec<DiskReader> {
        Self::BLOCK_SIZES
            .into_iter()
            .map(|size| Self::parts(disk, size))
            .chain([Self::apple_parts(disk)])
            .find(|parts| !parts.is_empty())
            .unwrap_or_default()
    }

    fn parts(disk: &DiskReader, block: u32) -> Vec<DiskReader> {
        let table = BlockSize::new(block)
            .and_then(|size| StreamDevice::new(ReadOnly::new(StdIo::new(disk.clone())), size).ok())
            .and_then(|mut device| hadris_part::sync::read(&mut device).ok());
        let block = u64::from(block);
        table
            .iter()
            .flat_map(|table| table.partitions())
            .filter(|part| !Self::HIDDEN.contains(&part.kind()))
            .map(|part| {
                disk.window(
                    part.start().saturating_mul(block),
                    part.len().saturating_mul(block),
                )
            })
            .collect()
    }

    fn apple_parts(disk: &DiskReader) -> Vec<DiskReader> {
        let first = Self::apple_entry(disk, 1);
        let count = u64::from(FieldReader::be_u32(&first, Self::APPLE_COUNT_AT));
        (1..=count.min(Self::MOST_APPLE_PARTS))
            .map(|number| Self::apple_entry(disk, number))
            .filter(|entry| entry.starts_with(Self::APPLE_MARK))
            .map(|entry| {
                let start = u64::from(FieldReader::be_u32(&entry, Self::APPLE_START_AT));
                let length = u64::from(FieldReader::be_u32(&entry, Self::APPLE_LENGTH_AT));
                disk.window(start * Self::APPLE_BLOCK, length * Self::APPLE_BLOCK)
            })
            .collect()
    }

    fn apple_entry(disk: &DiskReader, number: u64) -> Vec<u8> {
        let entry = disk.start_bytes(number * Self::APPLE_BLOCK, Self::APPLE_BLOCK as usize);
        [Vec::new(), entry.clone()][usize::from(entry.starts_with(Self::APPLE_MARK))].clone()
    }
}
