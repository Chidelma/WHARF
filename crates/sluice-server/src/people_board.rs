use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

use sluice_accounts::{AccountError, AccountStore, SignedIn};
use sluice_volumes::VolumeKind;

use crate::{
    BrowseError, DriveAccess, DriveView, PeopleReport, PersonView, SharedDrive, VaultKey, Visitor,
};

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
        let person = self.person(id)?;
        Some(SharedDrive {
            path: folder.join(&person.name),
            bucket: String::new(),
            access: DriveAccess::ReadWrite,
        })
    }

    pub fn report(&self) -> PeopleReport {
        let folder = self.folder().unwrap_or_default();
        let people = self.accounts.people();
        PeopleReport {
            vaults_connected: folder.is_dir(),
            vaults_folder: folder.display().to_string(),
            people: people.into_iter().map(Self::person_view).collect(),
        }
    }

    pub fn set_admin(&self, id: &str, admin: bool) -> Result<(), BrowseError> {
        let name = self.name_of(id)?;
        Ok(self.accounts.set_admin(&name, admin)?)
    }

    pub fn set_password(&self, id: &str, password: &str) -> Result<(), BrowseError> {
        let name = self.name_of(id)?;
        Ok(self.accounts.set_password(&name, password)?)
    }

    pub fn remove(&self, id: &str) -> Result<(), BrowseError> {
        let name = self.name_of(id)?;
        Ok(self.accounts.remove(&name)?)
    }

    pub fn move_to(
        &self,
        folder: &Path,
        save: &dyn Fn(&Path) -> Result<(), BrowseError>,
    ) -> Result<(), BrowseError> {
        self.check_everyone_there(folder)?;
        Self::make_folder(folder)?;
        save(folder)?;
        let mut place = self.folder.write().unwrap_or_else(PoisonError::into_inner);
        *place = Some(folder.to_path_buf());
        Ok(())
    }

    pub fn vault_view(id: &str) -> DriveView {
        DriveView {
            id: id.to_string(),
            name: String::from(Self::VAULT_NAME),
            path: String::new(),
            kind: VolumeKind::Internal,
            total_bytes: None,
            free_bytes: None,
            shared: true,
            writable: true,
            vault: true,
        }
    }

    fn person(&self, id: &str) -> Option<SignedIn> {
        self.accounts
            .people()
            .into_iter()
            .find(|person| VaultKey::of(&person.name) == id)
    }

    fn name_of(&self, id: &str) -> Result<String, BrowseError> {
        let person = self.person(id).ok_or(AccountError::NoSuchAccount)?;
        Ok(person.name)
    }

    fn person_view(person: SignedIn) -> PersonView {
        PersonView {
            id: VaultKey::of(&person.name),
            name: person.name,
            admin: person.admin,
        }
    }

    fn check_everyone_there(&self, folder: &Path) -> Result<(), BrowseError> {
        let people = self.accounts.people();
        people
            .iter()
            .find(|person| !folder.join(&person.name).is_dir())
            .map_or(Ok(()), |person| {
                Err(Self::left_behind(folder, &person.name))
            })
    }

    fn left_behind(folder: &Path, name: &str) -> BrowseError {
        BrowseError::BadSetting(format!(
            "The vault of {name} is not in {} yet. Copy all vaults there first, then choose this drive again",
            folder.display()
        ))
    }

    fn make_folder(folder: &Path) -> Result<(), BrowseError> {
        match fs::create_dir(folder) {
            Err(error) if error.kind() != ErrorKind::AlreadyExists => Err(BrowseError::BadSetting(
                format!("the Vaults folder cannot be made: {error}"),
            )),
            _ => Ok(()),
        }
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
