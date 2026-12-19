use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

use sluice_accounts::{AccountError, AccountStore};
use sluice_volumes::VolumeKind;

use crate::{BrowseError, DriveAccess, DriveView, SharedDrive, VaultKey, Visitor};

#[derive(Default)]
pub struct PeopleBoard {
    accounts: AccountStore,
    folder: RwLock<Option<PathBuf>>,
}

impl PeopleBoard {
    const VAULT_NAME: &'static str = "My vault";

    pub fn new(accounts: AccountStore, folder: Option<PathBuf>) -> Self {
        Self {
            accounts,
            folder: RwLock::new(folder),
        }
    }

    pub fn accounts(&self) -> &AccountStore {
        &self.accounts
    }

    pub fn folder(&self) -> Option<PathBuf> {
        self.folder
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn join(&self, name: &str, password: &str) -> Result<String, BrowseError> {
        let folder = self.folder().ok_or(BrowseError::NoVaults)?;
        self.accounts
            .create(name, password, &|name| Self::make_vault(&folder, name))
            .inspect_err(|error| Self::undo(error, &folder, name))
            .map_err(BrowseError::from)
    }

    pub fn visitor(&self, token: &str) -> Option<Visitor> {
        let person = self.accounts.signed_in(token)?;
        Some(Self::visitor_of(person.name, person.admin))
    }

    pub fn vault(&self, id: &str) -> Option<SharedDrive> {
        let folder = self.folder()?;
        let people = self.accounts.people();
        let person = people
            .iter()
            .find(|person| VaultKey::of(&person.name) == id)?;
        Some(SharedDrive {
            path: folder.join(&person.name),
            bucket: String::new(),
            access: DriveAccess::ReadWrite,
        })
    }

    pub fn vault_view(&self, id: &str) -> Option<DriveView> {
        self.vault(id).map(|_| DriveView {
            id: id.to_string(),
            name: String::from(Self::VAULT_NAME),
            path: String::new(),
            kind: VolumeKind::Internal,
            total_bytes: None,
            free_bytes: None,
            shared: true,
            writable: true,
            vault: true,
        })
    }

    fn visitor_of(name: String, admin: bool) -> Visitor {
        match admin {
            true => Visitor::Admin { name: Some(name) },
            false => Visitor::Person {
                vault: VaultKey::of(&name),
                name,
            },
        }
    }

    fn make_vault(folder: &Path, name: &str) -> Result<(), AccountError> {
        fs::create_dir(folder.join(name)).map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => AccountError::NameTaken,
            _ => AccountError::NotSaved(format!("the vault folder cannot be made: {error}")),
        })
    }

    fn undo(error: &AccountError, folder: &Path, name: &str) {
        if matches!(error, AccountError::NotSaved(_)) {
            drop(fs::remove_dir(folder.join(name.trim())));
        }
    }
}
