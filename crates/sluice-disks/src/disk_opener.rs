use std::path::Path;

use sluice_archives::{ArchiveError, ReadTree};

use crate::{
    DiskReader, ImageOpener, NamedTree, PartFinder, ProblemTree, VolumeKind, VolumeOpener,
    VolumesTree,
};

pub struct DiskOpener;

impl DiskOpener {
    const ENDINGS: [&'static str; 12] = [
        ".dmg",
        ".iso",
        ".img",
        ".raw",
        ".cdr",
        ".sparseimage",
        ".sparsebundle",
        ".qcow2",
        ".vmdk",
        ".vdi",
        ".vhd",
        ".vhdx",
    ];
    const NO_VOLUMES: &'static str = "Sluice does not know how the files on this disk are stored";

    pub fn opens(name: &str) -> bool {
        let lower = name.to_lowercase();
        Self::ENDINGS.iter().any(|ending| lower.ends_with(ending))
    }

    pub fn open(path: &Path) -> Result<Box<dyn ReadTree>, ArchiveError> {
        let disk = ImageOpener::open(path)?;
        let volumes = Self::volumes(&disk)
            .into_iter()
            .map(|opened| opened.unwrap_or_else(ProblemTree::named))
            .collect();
        Self::tree(volumes)
    }

    fn volumes(disk: &DiskReader) -> Vec<Result<NamedTree, ArchiveError>> {
        match VolumeKind::of(disk) {
            Some(kind) => VolumeOpener::open(kind, disk),
            None => PartFinder::find(disk)
                .iter()
                .filter_map(|part| Some((VolumeKind::of(part)?, part)))
                .flat_map(|(kind, part)| VolumeOpener::open(kind, part))
                .collect(),
        }
    }

    fn tree(mut volumes: Vec<NamedTree>) -> Result<Box<dyn ReadTree>, ArchiveError> {
        match volumes.len() {
            0 | 1 => volumes
                .pop()
                .map(|volume| volume.tree)
                .ok_or(ArchiveError::Unreadable(Self::NO_VOLUMES.to_string())),
            _ => Ok(Box::new(VolumesTree::new(volumes))),
        }
    }
}
