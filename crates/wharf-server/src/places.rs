use std::path::{Path, PathBuf};

use wharf_accounts::{AccountName, Share, ShareLevel, SharePlace};
use wharf_core::RelativePath;

use crate::{
    BrowseError, DriveAccess, DriveCatalog, HomePlace, PlaceId, PrivateFolders, SharedItem, Spot,
    VaultFolder, Visitor, WalkStart,
};

pub struct Places<'a> {
    catalog: &'a DriveCatalog,
    visitor: &'a Visitor,
}

impl<'a> Places<'a> {
    const LEFT_IN_PLACE: &'static str = "Someone shared this with you, so you cannot rename, move or delete it. You can change what is inside, or make a copy";
    const COPY_FIRST: &'static str =
        "Shared files and buckets do not work together. Use My files instead";
    const OPEN_FIRST: &'static str =
        "Open one of the shared folders first. Nothing can be added next to them";
    const THEIR_TRASH: &'static str =
        "What you delete here goes to the trash of the person who shared it";

    pub fn new(catalog: &'a DriveCatalog, visitor: &'a Visitor) -> Self {
        Self { catalog, visitor }
    }

    pub fn read(&self, id: &str, path: &str) -> Result<Spot, BrowseError> {
        self.spot(id, path, ShareLevel::View)
    }

    pub fn write(&self, id: &str, path: &str) -> Result<Spot, BrowseError> {
        self.spot(id, path, ShareLevel::Edit)
    }

    pub fn change(&self, id: &str, path: &str) -> Result<Spot, BrowseError> {
        let spot = self.write(id, path)?;
        match spot.is_top() {
            true => Err(BrowseError::NotYours(Self::LEFT_IN_PLACE)),
            false => Ok(spot),
        }
    }

    pub fn own(&self, id: &str) -> Result<Spot, BrowseError> {
        match PlaceId::parse(id) {
            PlaceId::Shared(_) => Err(BrowseError::NotYours(Self::THEIR_TRASH)),
            _ => self.write(id, ""),
        }
    }

    pub fn whole(&self, id: &str, need: ShareLevel) -> Result<PathBuf, BrowseError> {
        match PlaceId::parse(id) {
            PlaceId::Shared(_) => Err(BrowseError::NotYours(Self::COPY_FIRST)),
            _ => Ok(self.spot(id, "", need)?.root),
        }
    }

    pub fn name_of(&self, id: &str) -> Result<String, BrowseError> {
        match PlaceId::parse(id) {
            PlaceId::Drive(drive) => self.catalog.name_of(&drive),
            PlaceId::Mine(_) => Ok(HomePlace::Mine.title().to_string()),
            PlaceId::Shared(_) => Ok(HomePlace::Shared.title().to_string()),
            PlaceId::Machine(drive) => self.catalog.machine().name_of(&drive),
        }
    }

    pub fn upload(&self, id: &str, path: &str, name: &str) -> Result<(Spot, String), BrowseError> {
        match Self::is_shared_list(id, path) {
            true => self.new_version(id, name),
            false => self.new_file(id, path, name),
        }
    }

    fn new_file(&self, id: &str, path: &str, name: &str) -> Result<(Spot, String), BrowseError> {
        let spot = self.write(id, path)?;
        spot.check_new(name)?;
        Ok((spot, name.to_string()))
    }

    pub fn is_shared_list(id: &str, path: &str) -> bool {
        path.is_empty() && matches!(PlaceId::parse(id), PlaceId::Shared(_))
    }

    pub fn share_place(&self, id: &str, path: &str) -> Result<SharePlace, BrowseError> {
        match PlaceId::parse(id) {
            PlaceId::Mine(drive) => {
                self.write(id, path)?;
                Ok(SharePlace::new(self.name()?, &drive, path))
            }
            _ => Err(BrowseError::NotLocal),
        }
    }

    pub fn shared_items(&self, id: &str) -> Result<Vec<SharedItem>, BrowseError> {
        let PlaceId::Shared(drive) = PlaceId::parse(id) else {
            return Err(BrowseError::NotLocal);
        };
        self.catalog.people_drive(&drive)?;
        let book = self.catalog.people().shares().book();
        Ok(book
            .shared_with(self.name()?, &drive)
            .into_iter()
            .filter_map(|share| self.shared_item(&drive, share))
            .collect())
    }

    pub fn check_open(&self, id: &str, path: &str) -> Result<(), BrowseError> {
        let guard = self.guard_of_drive(id)?;
        Self::refuse_private(Self::is_private(guard, path))
    }

    pub fn walk_start(&self, id: &str, path: &str) -> Result<WalkStart, BrowseError> {
        match Self::is_shared_list(id, path) {
            true => Ok(WalkStart::of_shares(self.shared_items(id)?)),
            false => WalkStart::of_folder(&self.read(id, path)?, path),
        }
    }

    fn spot(&self, id: &str, path: &str, need: ShareLevel) -> Result<Spot, BrowseError> {
        Self::check_path(path)?;
        match PlaceId::parse(id) {
            PlaceId::Drive(drive) => self.on_drive(&drive, path, need),
            PlaceId::Mine(drive) => self.mine(&drive, path, need),
            PlaceId::Shared(drive) => self.shared(&drive, path, need),
            PlaceId::Machine(drive) => self.on_machine(&drive, path, need),
        }
    }

    fn on_machine(&self, drive: &str, path: &str, need: ShareLevel) -> Result<Spot, BrowseError> {
        self.check_machine()?;
        Self::check_reading(need)?;
        let root = self.catalog.machine().root(drive)?;
        let private = self.computer_private_folders(&root);
        Self::check_private(&private, &root, path)?;
        let spot = Spot::on_drive(root, path).with_level(ShareLevel::View);
        Ok(spot.keeping_private(private))
    }

    fn private_folders(&self, root: &Path) -> PrivateFolders {
        let drives = self.catalog.connected_drives().into_iter();
        Self::closed_folders(drives.map(|drive| drive.path).collect(), root)
    }

    fn computer_private_folders(&self, root: &Path) -> PrivateFolders {
        Self::closed_folders(self.catalog.vault_drives(), root)
    }

    fn closed_folders(mut drives: Vec<PathBuf>, root: &Path) -> PrivateFolders {
        drives.push(root.to_path_buf());
        PrivateFolders::of(&drives).with_system_areas()
    }

    fn check_private(private: &PrivateFolders, root: &Path, path: &str) -> Result<(), BrowseError> {
        Self::refuse_private(private.covers(root, path))
    }

    fn refuse_private(private: bool) -> Result<(), BrowseError> {
        match private {
            true => Err(BrowseError::NotFound),
            false => Ok(()),
        }
    }

    fn guard_of_drive(&self, id: &str) -> Result<Option<(PathBuf, PrivateFolders)>, BrowseError> {
        match PlaceId::parse(id) {
            PlaceId::Drive(drive) => Ok(Some(self.shared_guard(&drive)?)),
            PlaceId::Machine(drive) => Ok(Some(self.computer_guard(&drive)?)),
            _ => Ok(None),
        }
    }

    fn shared_guard(&self, drive: &str) -> Result<(PathBuf, PrivateFolders), BrowseError> {
        let root = self.catalog.shared_root(drive)?;
        let private = self.private_folders(&root);
        Ok((root, private))
    }

    fn computer_guard(&self, drive: &str) -> Result<(PathBuf, PrivateFolders), BrowseError> {
        let root = self.catalog.machine().root(drive)?;
        let private = self.computer_private_folders(&root);
        Ok((root, private))
    }

    fn is_private(guard: Option<(PathBuf, PrivateFolders)>, path: &str) -> bool {
        guard.is_some_and(|(root, private)| private.covers(&root, path))
    }

    fn check_machine(&self) -> Result<(), BrowseError> {
        match self.visitor.is_machine() {
            true => Ok(()),
            false => Err(BrowseError::NotLocal),
        }
    }

    fn check_reading(need: ShareLevel) -> Result<(), BrowseError> {
        match need {
            ShareLevel::View => Ok(()),
            ShareLevel::Edit => Err(BrowseError::MachineReadOnly),
        }
    }

    fn check_path(path: &str) -> Result<(), BrowseError> {
        match path.is_empty() || RelativePath::parse(path).is_ok() {
            true => Ok(()),
            false => Err(BrowseError::BadPath),
        }
    }

    fn on_drive(&self, drive: &str, path: &str, need: ShareLevel) -> Result<Spot, BrowseError> {
        self.check_admin()?;
        let root = self.drive_root(drive, need)?;
        let private = self.private_folders(&root);
        Self::check_private(&private, &root, path)?;
        Ok(Spot::on_drive(root, path).keeping_private(private))
    }

    fn drive_root(&self, drive: &str, need: ShareLevel) -> Result<PathBuf, BrowseError> {
        match need {
            ShareLevel::View => self.catalog.shared_root(drive),
            ShareLevel::Edit => self.catalog.writable_root(drive),
        }
    }

    fn check_admin(&self) -> Result<(), BrowseError> {
        match self.visitor.is_admin() {
            true => Ok(()),
            false => Err(BrowseError::NotLocal),
        }
    }

    fn mine(&self, drive: &str, path: &str, need: ShareLevel) -> Result<Spot, BrowseError> {
        let name = self.name()?;
        let root = self.vault(drive, name, need)?;
        Self::make_missing(&root, name)?;
        Ok(Spot::in_vault(root, path))
    }

    fn make_missing(root: &std::path::Path, name: &str) -> Result<(), BrowseError> {
        let drive = root.ancestors().nth(2).unwrap_or(root);
        match root.is_dir() {
            true => Ok(()),
            false => Ok(VaultFolder::open(drive, name)?),
        }
    }

    fn shared(&self, drive: &str, path: &str, need: ShareLevel) -> Result<Spot, BrowseError> {
        let (label, rest) = path.split_once('/').unwrap_or((path, ""));
        let share = self.share_called(drive, label)?;
        let level = self.level_of(&share)?;
        self.check_level(level, need)?;
        let spot = Spot::in_share(
            self.owner_vault(&share, need)?,
            &share.place.path,
            &share.label,
            rest,
        );
        spot.with_level(level).checked()
    }

    fn share_called(&self, drive: &str, label: &str) -> Result<Share, BrowseError> {
        let book = self.catalog.people().shares().book();
        book.shared_with(self.name()?, drive)
            .into_iter()
            .find(|share| share.label == label)
            .ok_or(Self::not_there(label))
    }

    fn not_there(label: &str) -> BrowseError {
        match label.is_empty() {
            true => BrowseError::NotYours(Self::OPEN_FIRST),
            false => BrowseError::NotFound,
        }
    }

    fn level_of(&self, share: &Share) -> Result<ShareLevel, BrowseError> {
        share.level_for(self.name()?).ok_or(BrowseError::NotFound)
    }

    fn check_level(&self, level: ShareLevel, need: ShareLevel) -> Result<(), BrowseError> {
        match level >= need {
            true => Ok(()),
            false => Err(BrowseError::ViewOnly),
        }
    }

    fn owner_vault(&self, share: &Share, need: ShareLevel) -> Result<PathBuf, BrowseError> {
        let owner = self
            .catalog
            .people()
            .full_name(&share.place.owner)
            .ok_or(BrowseError::NotFound)?;
        self.vault(&share.place.drive, &owner, need)
    }

    fn vault(&self, drive: &str, name: &str, need: ShareLevel) -> Result<PathBuf, BrowseError> {
        let drive = self.catalog.people_drive(drive)?;
        match (need, drive.access) {
            (ShareLevel::Edit, DriveAccess::ReadOnly) => Err(BrowseError::ReadOnly),
            _ => Ok(VaultFolder::of(&drive.path, name)),
        }
    }

    fn new_version(&self, id: &str, name: &str) -> Result<(Spot, String), BrowseError> {
        let spot = self.write(id, name).map_err(Self::no_new_item)?;
        match spot.full().is_file() {
            true => Ok(spot.folder_of()),
            false => Err(BrowseError::NotYours(Self::OPEN_FIRST)),
        }
    }

    fn no_new_item(error: BrowseError) -> BrowseError {
        match error {
            BrowseError::NotFound => BrowseError::NotYours(Self::OPEN_FIRST),
            other => other,
        }
    }

    fn shared_item(&self, drive: &str, share: Share) -> Option<SharedItem> {
        let spot = self.shared(drive, &share.label, ShareLevel::View).ok()?;
        let owner = self.catalog.people().full_name(&share.place.owner)?;
        SharedItem::find(&spot, owner, share)
    }

    fn name(&self) -> Result<&str, BrowseError> {
        self.visitor
            .name()
            .filter(|name| !AccountName::key(name).is_empty())
            .ok_or(BrowseError::SignInNeeded)
    }
}
