use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;

use sluice_accounts::{App, AppStore};

use crate::{
    AppDrive, AppFolder, AppKeyView, AppLimits, AppReport, AppRequest, AppView, BrowseError,
    DriveAccess, DriveCatalog, SharedDrive,
};

#[derive(Default)]
pub struct AppBoard {
    store: AppStore,
    address: String,
}

impl AppBoard {
    const ANY_ADDRESS: &'static str = "name-of-this-server";

    pub fn new(store: AppStore, listen: SocketAddr) -> Self {
        let host = match listen.ip().is_unspecified() {
            true => format!("{}:{}", Self::ANY_ADDRESS, listen.port()),
            false => listen.to_string(),
        };
        Self {
            store,
            address: format!("http://{host}"),
        }
    }

    pub fn store(&self) -> &AppStore {
        &self.store
    }

    pub fn report(&self, catalog: &DriveCatalog) -> AppReport {
        let drives = catalog.connected_drives();
        let apps = self.store.apps().into_iter();
        AppReport {
            address: self.address.clone(),
            guarded: !catalog.may_change_settings(IpAddr::V4(Ipv4Addr::LOCALHOST)),
            apps: apps.map(|app| Self::view_of(app, &drives)).collect(),
            drives: Self::offered(catalog, &drives),
        }
    }

    pub fn add(
        &self,
        catalog: &DriveCatalog,
        request: &AppRequest,
    ) -> Result<AppKeyView, BrowseError> {
        let drive = catalog.writable_root(&request.drive)?;
        let app = self.store.add(&request.name, drive.clone(), &|name| {
            AppFolder::make_new(&drive, name)
        })?;
        Ok(Self::key_of(app))
    }

    pub fn renew_key(&self, name: &str) -> Result<AppKeyView, BrowseError> {
        Ok(Self::key_of(self.store.renew_key(name)?))
    }

    pub fn set_limits(&self, name: &str, limits: AppLimits) -> Result<(), BrowseError> {
        let AppLimits {
            file_bytes,
            space_bytes,
        } = limits;
        Ok(self.store.set_limits(name, file_bytes, space_bytes)?)
    }

    fn offered(catalog: &DriveCatalog, drives: &[SharedDrive]) -> Vec<AppDrive> {
        let open = catalog.people_drives();
        let mut writable: Vec<&SharedDrive> = drives
            .iter()
            .filter(|drive| Self::is_writable(drive))
            .collect();
        writable.sort_by_key(|drive| open.iter().any(|known| known.path == drive.path));
        writable
            .into_iter()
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
        }
    }

    fn view_of(app: App, drives: &[SharedDrive]) -> AppView {
        let drive = drives.iter().find(|drive| drive.path == app.drive);
        AppView {
            drive_name: Self::name_of(&app.drive),
            connected: drive.is_some(),
            writable: drive.is_some_and(Self::is_writable),
            name: app.name,
            access_key: app.access_key,
            file_bytes: app.file_bytes,
            space_bytes: app.space_bytes,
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
