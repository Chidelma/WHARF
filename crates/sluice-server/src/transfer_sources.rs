use std::sync::Arc;

use sluice_files::{CopySource, DiskSource, DriveRoot, ItemName, ItemPath, TransferAction};

use crate::{ArchivePlace, ArchiveSource, BrowseError, ContainerLibrary, Spot};

pub struct TransferSources {
    pub items: Vec<ItemPath>,
    pub reader: Box<dyn CopySource>,
}

impl TransferSources {
    const SEPARATOR: char = '/';

    pub fn find(
        origins: &[Spot],
        library: Arc<ContainerLibrary>,
        action: TransferAction,
    ) -> Result<Self, BrowseError> {
        let places = origins
            .iter()
            .filter_map(|spot| ArchivePlace::find_inside(&spot.root, &spot.path).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        match places.is_empty() {
            true => Self::on_disk(origins),
            false => Self::in_archive(library, origins, action, places),
        }
    }

    fn on_disk(origins: &[Spot]) -> Result<Self, BrowseError> {
        let items = origins
            .iter()
            .map(|spot| Ok(DriveRoot::open(&spot.root)?.item(&spot.path)?))
            .collect::<Result<Vec<_>, BrowseError>>()?;
        Ok(Self {
            items,
            reader: Box::new(DiskSource),
        })
    }

    fn in_archive(
        library: Arc<ContainerLibrary>,
        origins: &[Spot],
        action: TransferAction,
        places: Vec<ArchivePlace>,
    ) -> Result<Self, BrowseError> {
        Self::check_allowed(origins, action, &places)?;
        let file = places[0].file.clone();
        Self::check_present(&library, &places)?;
        let items = places
            .iter()
            .zip(origins)
            .map(|(place, spot)| Self::item_of(place, spot))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            items,
            reader: Box::new(ArchiveSource::new(library, file)),
        })
    }

    fn check_allowed(
        origins: &[Spot],
        action: TransferAction,
        places: &[ArchivePlace],
    ) -> Result<(), BrowseError> {
        let same = places.iter().all(|place| place.file == places[0].file);
        let all = places.len() == origins.len();
        let copy = action == TransferAction::Copy;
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

    fn item_of(place: &ArchivePlace, spot: &Spot) -> Result<ItemPath, BrowseError> {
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
            root: DriveRoot::open(&spot.root)?.real().to_path_buf(),
            parent,
            name: name.to_string(),
            relative: spot.path.clone(),
        })
    }
}
