use std::net::{IpAddr, SocketAddr};
use std::path::Path;

use wharf_accounts::{AddressRange, App, AppStore, KeyLimit, LimitedKey};

use crate::{
    AppDrive, AppFolder, AppKeyView, AppLimits, AppReport, AppRequest, AppView, BrowseError, Clock,
    DriveAccess, DriveCatalog, DriveKey, KeyRequest, KeyView, Refusal, RefusalBook, S3Error,
    SharedDrive,
};

#[derive(Default)]
pub struct AppBoard {
    store: AppStore,
    address: String,
    port: u16,
    refusals: RefusalBook,
}

impl AppBoard {
    const UNKNOWN_ADDRESS: &'static str = "of this request";
    const ANY_ADDRESS: &'static str = "name-of-this-server";

    pub fn new(store: AppStore, listen: SocketAddr) -> Self {
        let host = match listen.ip().is_unspecified() {
            true => format!("{}:{}", Self::ANY_ADDRESS, listen.port()),
            false => listen.to_string(),
        };
        Self {
            store,
            address: format!("http://{host}"),
            port: listen.port(),
            refusals: RefusalBook::default(),
        }
    }

    pub fn store(&self) -> &AppStore {
        &self.store
    }

    pub fn report(&self, catalog: &DriveCatalog) -> AppReport {
        let drives = catalog.connected_drives();
        let book = self.store.book();
        AppReport {
            address: self.address.clone(),
            port: self.port,
            apps: book
                .apps
                .iter()
                .map(|app| self.view_of(app, &drives))
                .collect(),
            drives: Self::offered(catalog, &drives),
        }
    }

    pub fn add(
        &self,
        catalog: &DriveCatalog,
        request: &AppRequest,
    ) -> Result<AppKeyView, BrowseError> {
        let drive = catalog.writable_root(&request.drive)?;
        Self::check_not_for_people(catalog, &drive)?;
        let allow = Self::ranges_of(&request.allow)?;
        let app = self
            .store
            .add(&request.name, drive.clone(), allow, &|name| {
                AppFolder::make_new(&drive, name)
            })?;
        Ok(Self::key_of(app))
    }

    pub fn group_on(&self, drive: &Path) -> Option<String> {
        let apps = self.store.book().apps.into_iter();
        apps.filter(|app| app.drive == drive)
            .map(|app| app.name)
            .next()
    }

    pub fn check_free(&self, drive: &Path) -> Result<(), BrowseError> {
        self.group_on(drive)
            .map_or(Ok(()), |group| Err(BrowseError::UsedByApps(group)))
    }

    fn check_not_for_people(catalog: &DriveCatalog, drive: &Path) -> Result<(), BrowseError> {
        match catalog.setup().is_open(drive) {
            true => Err(BrowseError::OpenForPeople),
            false => Ok(()),
        }
    }

    pub fn renew_key(&self, name: &str) -> Result<AppKeyView, BrowseError> {
        Ok(Self::key_of(self.store.renew_key(name)?))
    }

    pub fn add_key(&self, name: &str, request: KeyRequest) -> Result<AppKeyView, BrowseError> {
        let limit = KeyLimit {
            prefix: request.prefix,
            read_only: request.read_only,
        };
        let key = self.store.add_key(name, &request.name, limit)?;
        Ok(Self::limited_key_of(name, key))
    }

    pub fn remove_key(&self, name: &str, key_name: &str) -> Result<(), BrowseError> {
        Ok(self.store.remove_key(name, key_name)?)
    }

    pub fn set_limits(&self, name: &str, limits: AppLimits) -> Result<(), BrowseError> {
        let AppLimits {
            file_bytes,
            space_bytes,
        } = limits;
        Ok(self.store.set_limits(name, file_bytes, space_bytes)?)
    }

    pub fn set_allow(&self, name: &str, allow: &[String]) -> Result<(), BrowseError> {
        Ok(self.store.set_allow(name, Self::ranges_of(allow)?)?)
    }

    pub fn remove(&self, name: &str) -> Result<(), BrowseError> {
        self.store.remove(name)?;
        self.refusals.forget(name);
        Ok(())
    }

    pub fn check_address(&self, app: &App, address: Option<IpAddr>) -> Result<(), S3Error> {
        address
            .filter(|address| app.admits(*address))
            .map(drop)
            .ok_or_else(|| self.refused(app, address))
    }

    fn refused(&self, app: &App, address: Option<IpAddr>) -> S3Error {
        let address = address.map(|address| address.to_canonical());
        address
            .into_iter()
            .for_each(|address| self.refusals.note(&app.name, address, Clock::now_seconds()));
        let shown = address.map_or_else(
            || String::from(Self::UNKNOWN_ADDRESS),
            |address| address.to_string(),
        );
        S3Error::AddressRefused(format!(
            "The security group {} does not allow the address {shown}.",
            app.name
        ))
    }

    fn ranges_of(texts: &[String]) -> Result<Vec<AddressRange>, BrowseError> {
        texts
            .iter()
            .map(|text| AddressRange::parse(text).map_err(BrowseError::BadSetting))
            .collect()
    }

    fn refusal_of(&self, app: &App) -> Option<Refusal> {
        self.refusals
            .last(&app.name)
            .filter(|(address, _)| !app.admits(*address))
            .map(|(address, at)| Refusal {
                address: address.to_string(),
                at,
            })
    }

    fn offered(catalog: &DriveCatalog, drives: &[SharedDrive]) -> Vec<AppDrive> {
        let open = catalog.people_drives();
        drives
            .iter()
            .filter(|drive| Self::is_writable(drive))
            .filter(|drive| !open.iter().any(|known| known.path == drive.path))
            .map(|drive| AppDrive {
                id: catalog.id_of(&drive.path),
                name: Self::name_of(&drive.path),
            })
            .collect()
    }

    fn key_of(app: App) -> AppKeyView {
        AppKeyView {
            name: app.name,
            access_key: app.access_key,
            secret_key: app.secret_key,
            key_name: String::new(),
            prefix: String::new(),
            read_only: false,
        }
    }

    fn limited_key_of(name: &str, key: LimitedKey) -> AppKeyView {
        AppKeyView {
            name: name.to_string(),
            access_key: key.access_key,
            secret_key: key.secret_key,
            key_name: key.name,
            prefix: key.limit.prefix,
            read_only: key.limit.read_only,
        }
    }

    fn key_view_of(key: &LimitedKey) -> KeyView {
        KeyView {
            name: key.name.clone(),
            access_key: key.access_key.clone(),
            prefix: key.limit.prefix.clone(),
            read_only: key.limit.read_only,
        }
    }

    fn view_of(&self, app: &App, drives: &[SharedDrive]) -> AppView {
        let drive = drives.iter().find(|drive| drive.path == app.drive);
        AppView {
            drive: DriveKey::of(&app.drive),
            drive_name: Self::name_of(&app.drive),
            connected: drive.is_some(),
            writable: drive.is_some_and(Self::is_writable),
            name: app.name.clone(),
            access_key: app.access_key.clone(),
            allow: app.allow.iter().copied().map(String::from).collect(),
            refused: self.refusal_of(app),
            file_bytes: app.file_bytes,
            space_bytes: app.space_bytes,
            keys: app.keys.iter().map(Self::key_view_of).collect(),
        }
    }

    fn is_writable(drive: &SharedDrive) -> bool {
        drive.access == DriveAccess::ReadWrite
    }

    fn name_of(drive: &Path) -> String {
        let name = drive.file_name().unwrap_or(drive.as_os_str());
        name.to_string_lossy().into_owned()
    }
}
