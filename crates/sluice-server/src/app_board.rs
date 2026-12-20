use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;

use sluice_accounts::{App, AppBook, AppStore, Group};

use crate::{
    AppDrive, AppFolder, AppKeyView, AppLimits, AppReport, AppRequest, AppView, BrowseError, Clock,
    DriveAccess, DriveCatalog, DriveKey, GroupRequest, GroupView, Refusal, RefusalBook, S3Error,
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
        let apps = book.apps.iter();
        AppReport {
            address: self.address.clone(),
            port: self.port,
            guarded: !catalog.may_change_settings(IpAddr::V4(Ipv4Addr::LOCALHOST)),
            apps: apps.map(|app| self.view_of(&book, app, &drives)).collect(),
            groups: Self::groups_of(&book),
            drives: Self::offered(catalog, &drives),
        }
    }

    pub fn add(
        &self,
        catalog: &DriveCatalog,
        request: &AppRequest,
    ) -> Result<AppKeyView, BrowseError> {
        let drive = catalog.writable_root(&request.drive)?;
        let app = self
            .store
            .add(&request.name, drive.clone(), &request.groups, &|name| {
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

    pub fn save_group(&self, name: &str, request: &GroupRequest) -> Result<(), BrowseError> {
        let rules = request.rules.iter();
        let rules = rules
            .map(|rule| rule.rule(self.port))
            .collect::<Result<_, _>>()?;
        Ok(self.store.save_group(name, rules)?)
    }

    pub fn remove(&self, name: &str) -> Result<(), BrowseError> {
        self.store.remove(name)?;
        self.refusals.forget(name);
        Ok(())
    }

    pub fn check_address(&self, app: &App, address: Option<IpAddr>) -> Result<(), S3Error> {
        address
            .filter(|address| self.store.admits(app, *address, self.port))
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
            "No security group of this app allows the address {shown}."
        ))
    }

    fn groups_of(book: &AppBook) -> Vec<GroupView> {
        let view = |group: &Group| GroupView {
            apps: book.users_of(&group.name),
            name: group.name.clone(),
            rules: group.rules.clone(),
        };
        book.groups.iter().map(view).collect()
    }

    fn refusal_of(&self, book: &AppBook, app: &App) -> Option<Refusal> {
        self.refusals
            .last(&app.name)
            .filter(|(address, _)| !book.admits(app, *address, self.port))
            .map(|(address, at)| Refusal {
                address: address.to_string(),
                at,
            })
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

    fn view_of(&self, book: &AppBook, app: &App, drives: &[SharedDrive]) -> AppView {
        let drive = drives.iter().find(|drive| drive.path == app.drive);
        AppView {
            drive: DriveKey::of(&app.drive),
            drive_name: Self::name_of(&app.drive),
            connected: drive.is_some(),
            writable: drive.is_some_and(Self::is_writable),
            name: app.name.clone(),
            access_key: app.access_key.clone(),
            groups: app.groups.clone(),
            refused: self.refusal_of(book, app),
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
