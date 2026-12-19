use std::fmt::Display;

use hadris_fat::exfat::sync::ExFatFs;
use hadris_fat::sync::FatFs;
use hadris_fs::MountOptions;
use hadris_io::StdIo;
use hadris_iso::Namespace;
use hadris_iso::sync::IsoFs;
use hadris_ntfs::sync::NtfsFs;
use hadris_storage::sync::StreamDevice;
use hadris_storage::{BlockSize, ReadOnly};
use hadris_udf::sync::UdfFs;
use sluice_archives::ArchiveError;

use crate::{ApfsTree, DiskReader, ExtTree, HfsTree, NamedTree, VolumeKind, VolumeTree};

pub struct VolumeOpener;

type Device = StreamDevice<ReadOnly<StdIo<DiskReader>>>;

impl VolumeOpener {
    const SECTOR_BYTES: u32 = 512;
    const DISC_BYTES: u32 = 2048;

    pub fn open(kind: VolumeKind, reader: &DiskReader) -> Vec<Result<NamedTree, ArchiveError>> {
        match kind {
            VolumeKind::Apfs => ApfsTree::open_all(reader),
            VolumeKind::Hfs => vec![HfsTree::open(reader.clone())],
            VolumeKind::Ext => vec![ExtTree::open(reader.clone())],
            VolumeKind::Locked => vec![Err(ArchiveError::Locked)],
            other => vec![Self::mount(other, reader)],
        }
    }

    fn mount(kind: VolumeKind, reader: &DiskReader) -> Result<NamedTree, ArchiveError> {
        match kind {
            VolumeKind::Ntfs => Self::ntfs(reader),
            VolumeKind::ExFat => Self::exfat(reader),
            VolumeKind::Fat => Self::fat(reader),
            VolumeKind::Udf => Self::udf(reader).or_else(|_| Self::iso(reader)),
            _ => Self::iso(reader),
        }
    }

    fn ntfs(reader: &DiskReader) -> Result<NamedTree, ArchiveError> {
        let device = Self::device(reader, Self::SECTOR_BYTES)?;
        let system = NtfsFs::mount(device, Self::options()).map_err(Self::error)?;
        Ok(VolumeTree::named(system))
    }

    fn exfat(reader: &DiskReader) -> Result<NamedTree, ArchiveError> {
        let device = Self::device(reader, Self::SECTOR_BYTES)?;
        let system = ExFatFs::mount(device, Self::options()).map_err(Self::error)?;
        Ok(VolumeTree::named(system))
    }

    fn fat(reader: &DiskReader) -> Result<NamedTree, ArchiveError> {
        let device = Self::device(reader, Self::SECTOR_BYTES)?;
        let system = FatFs::mount(device, Self::options()).map_err(Self::error)?;
        Ok(VolumeTree::named(system))
    }

    fn udf(reader: &DiskReader) -> Result<NamedTree, ArchiveError> {
        let device = Self::device(reader, Self::DISC_BYTES)?;
        let system = UdfFs::mount(device, Self::options()).map_err(Self::error)?;
        Ok(VolumeTree::named(system))
    }

    fn iso(reader: &DiskReader) -> Result<NamedTree, ArchiveError> {
        let mut best = Self::iso_names(reader, Namespace::Preferred)?;
        match Self::has_long_names(&mut best)? {
            true => Ok(best),
            false => Ok(Self::iso_names(reader, Namespace::Joliet).unwrap_or(best)),
        }
    }

    fn has_long_names(volume: &mut NamedTree) -> Result<bool, ArchiveError> {
        let entries = volume.tree.list("")?;
        Ok(entries
            .iter()
            .any(|entry| entry.name.contains(char::is_lowercase)))
    }

    fn iso_names(reader: &DiskReader, names: Namespace) -> Result<NamedTree, ArchiveError> {
        let device = Self::device(reader, Self::DISC_BYTES)?;
        let system = IsoFs::mount_namespace(device, Self::options(), names).map_err(Self::error)?;
        Ok(VolumeTree::named(system))
    }

    fn options() -> MountOptions {
        MountOptions::new().read_only()
    }

    fn device(reader: &DiskReader, block: u32) -> Result<Device, ArchiveError> {
        let size = BlockSize::new(block).ok_or(ArchiveError::NotAFolder)?;
        StreamDevice::new(ReadOnly::new(StdIo::new(reader.clone())), size).map_err(Self::error)
    }

    fn error(error: impl Display) -> ArchiveError {
        ArchiveError::Unreadable(error.to_string())
    }
}
