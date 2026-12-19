use std::io;
use std::path::Path;

use sluice_archives::ArchiveError;
use sluice_core::SparseBundle;

use crate::{
    BandImage, BlockMap, DiskImage, DiskReader, DmgMap, FileImage, ImageFile, ImageKind,
    MappedImage, PagedImage, QcowMap, SparseTable, VdiTable, VhdTable, VhdxTable, VmdkMap,
};

pub struct ImageOpener;

impl ImageOpener {
    const SPLIT: &'static str = "this disk is stored in several files";

    pub fn open(path: &Path) -> Result<DiskReader, ArchiveError> {
        match SparseBundle::is_bundle(path) {
            true => Self::bundle(path),
            false => Self::file(path),
        }
    }

    fn bundle(path: &Path) -> Result<DiskReader, ArchiveError> {
        match BandImage::is_locked(path) {
            true => Err(ArchiveError::Locked),
            false => Ok(DiskReader::new(Box::new(PagedImage::new(BandImage::open(
                path,
            )?)))),
        }
    }

    fn file(path: &Path) -> Result<DiskReader, ArchiveError> {
        let mut file = PagedImage::new(FileImage::open(path)?);
        match Self::kind(&mut file)? {
            ImageKind::Plain => Ok(DiskReader::new(Box::new(file))),
            ImageKind::Locked => Err(ArchiveError::Locked),
            ImageKind::Split => Err(ArchiveError::Unreadable(Self::SPLIT.to_string())),
            kind => {
                let map = Self::map(kind, path, &mut file)?;
                Ok(DiskReader::new(Box::new(MappedImage::new(file, map))))
            }
        }
    }

    fn kind(file: &mut ImageFile) -> io::Result<ImageKind> {
        let length = file.size().min(ImageKind::MARK_BYTES as u64);
        let head = file.bytes(0, length as usize)?;
        let foot = file.bytes(file.size() - length, length as usize)?;
        Ok(ImageKind::of(&head, &foot))
    }

    fn map(kind: ImageKind, path: &Path, file: &mut ImageFile) -> io::Result<Box<dyn BlockMap>> {
        Ok(match kind {
            ImageKind::Sparse => Box::new(SparseTable::read(file)?),
            ImageKind::Qcow => Box::new(QcowMap::read(file)?),
            ImageKind::Vmdk => Box::new(VmdkMap::read(file)?),
            ImageKind::Vdi => Box::new(VdiTable::read(file)?),
            ImageKind::Vhd => Box::new(VhdTable::read(file)?),
            ImageKind::Vhdx => Box::new(VhdxTable::read(file)?),
            _ => Box::new(Self::dmg(path)?),
        })
    }

    fn dmg(path: &Path) -> io::Result<DmgMap> {
        let file = PagedImage::new(FileImage::open(path)?);
        DmgMap::read(DiskReader::new(Box::new(file)))
    }
}
