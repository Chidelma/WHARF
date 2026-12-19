use std::sync::Arc;

use sluice_files::{CopySource, DiskSource, DriveRoot, ItemName, ItemPath, TransferAction};

use crate::{ArchivePlace, ArchiveSource, BrowseError, ContainerLibrary, TransferRequest};

pub struct TransferSources {
    pub items: Vec<ItemPath>,
    pub reader: Box<dyn CopySource>,
}

impl TransferSources {
    const SEPARATOR: char = '/';

    pub fn find(
        root: &DriveRoot,
        library: Arc<ContainerLibrary>,
        request: &TransferRequest,
    ) -> Result<Self, BrowseError> {
        let places = request
            .paths
            .iter()
            .filter_map(|path| ArchivePlace::find_inside(root.real(), path).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        match places.is_empty() {
            true => Self::on_disk(root, request),
            false => Self::in_archive(library, request, places),
        }
    }

    fn on_disk(root: &DriveRoot, request: &TransferRequest) -> Result<Self, BrowseError> {
        let items = request
            .paths
            .iter()
            .map(|path| root.item(path))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            items,
            reader: Box::new(DiskSource),
        })
    }

    fn in_archive(
        library: Arc<ContainerLibrary>,
        request: &TransferRequest,
        places: Vec<ArchivePlace>,
    ) -> Result<Self, BrowseError> {
        Self::check_allowed(request, &places)?;
        let file = places[0].file.clone();
        Self::check_present(&library, &places)?;
        let items = places
            .iter()
            .zip(&request.paths)
            .map(|(place, path)| Self::item_of(place, path))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            items,
            reader: Box::new(ArchiveSource::new(library, file)),
        })
    }

    fn check_allowed(
        request: &TransferRequest,
        places: &[ArchivePlace],
    ) -> Result<(), BrowseError> {
        let same = places.iter().all(|place| place.file == places[0].file);
        let all = places.len() == request.paths.len();
        let copy = request.action == TransferAction::Copy;
        match (copy, same && all) {
            (false, _) => Err(BrowseError::ReadOnly),
            (true, false) => Err(BrowseError::BadPath),
            (true, true) => Ok(()),
        }
    }

    fn check_present(
        library: &ContainerLibrary,
        places: &[ArchivePlace],
    ) -> Result<(), BrowseError> {
        let mut tree = library.open(&places[0].file)?;
        places
            .iter()
            .try_for_each(|place| tree.find(&place.inner).map(drop))?;
        Ok(())
    }

    fn item_of(place: &ArchivePlace, path: &str) -> Result<ItemPath, BrowseError> {
        let (folder, name) = place
            .inner
            .rsplit_once(Self::SEPARATOR)
            .unwrap_or(("", &place.inner));
        ItemName::check(name)?;
        let parent = folder
            .split(Self::SEPARATOR)
            .filter(|part| !part.is_empty())
            .fold(place.file.clone(), |parent, part| parent.join(part));
        Ok(ItemPath {
            parent,
            name: name.to_string(),
            relative: path.to_string(),
        })
    }
}
