use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{PoisonError, RwLock};

use sluice_accounts::{AccountError, AccountStore, SignedIn};

use crate::{
    BrowseError, DriveAccess, NetworkFolders, PeoplePlaces, PeopleReport, PersonView, SharedDrive,
    SharedFolder, VaultKey, Visitor,
};

pub struct PeopleBoard {
    accounts: AccountStore,
    places: RwLock<PeoplePlaces>,
    folders: NetworkFolders,
}

impl PeopleBoard {
    pub fn new(accounts: AccountStore, places: PeoplePlaces, folders: NetworkFolders) -> Self {
        Self {
            accounts,
            places: RwLock::new(places),
            folders,
        }
    }

    pub fn accounts(&self) -> &AccountStore {
        &self.accounts
    }

    pub fn open_folder(&self) -> Result<PathBuf, BrowseError> {
        let folder = self.places().vaults.ok_or(BrowseError::NoVaults)?;
        self.folders.check(&folder)?;
        Ok(folder)
    }

    pub fn places(&self) -> PeoplePlaces {
        self.places
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn join(&self, name: &str, password: &str) -> Result<String, BrowseError> {
        let folder = self.open_folder()?;
        self.accounts
            .create(name, password, &|name| Self::make_vault(&folder, name))
            .inspect_err(|error| Self::undo(error, &folder, name))
            .map_err(BrowseError::from)
    }

    pub fn network_visitor(&self, name: &str) -> Result<Visitor, BrowseError> {
        let folder = self.open_folder()?;
        let person = self
            .accounts
            .from_network(name, &|name| Self::open_vault(&folder, name))?;
        Ok(Self::visitor_of(person.name, person.admin))
    }

    pub fn is_from_network(&self, name: &str) -> bool {
        self.person(&VaultKey::of(name))
            .is_some_and(|person| person.network)
    }

    pub fn visitor(&self, token: &str) -> Option<Visitor> {
        let person = self.accounts.signed_in(token)?;
        Some(Self::visitor_of(person.name, person.admin))
    }

    pub fn home(&self, id: &str) -> Option<SharedDrive> {
        let path = match id {
            VaultKey::SHARED => self.places().shared,
            _ => self.vault(id),
        };
        path.map(|path| SharedDrive {
            path,
            bucket: String::new(),
            access: DriveAccess::ReadWrite,
        })
    }

    pub fn report(&self) -> PeopleReport {
        let places = self.places();
        let connected = self.open_folder().is_ok_and(|folder| folder.is_dir());
        let folder = places.vaults.unwrap_or_default();
        let shared = places.shared.unwrap_or_default();
        let people = self.accounts.people();
        PeopleReport {
            vaults_connected: connected,
            vaults_folder: folder.display().to_string(),
            shared_folder: shared.display().to_string(),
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
        next: &PeoplePlaces,
        save: &dyn Fn(&PeoplePlaces) -> Result<(), BrowseError>,
    ) -> Result<(), BrowseError> {
        let current = self.places().shared;
        let vaults = next.vaults.as_deref().ok_or(BrowseError::NoVaults)?;
        let shared = next.shared.as_deref().ok_or(BrowseError::NoVaults)?;
        self.check_everyone_there(vaults)?;
        SharedFolder::prepare(shared, current.as_deref())?;
        Self::make_folder(vaults)?;
        save(next)?;
        let mut places = self.places.write().unwrap_or_else(PoisonError::into_inner);
        places.clone_from(next);
        Ok(())
    }

    fn vault(&self, id: &str) -> Option<PathBuf> {
        let folder = self.places().vaults?;
        self.person(id).map(|person| folder.join(person.name))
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
            network: person.network,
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

    fn open_vault(folder: &Path, name: &str) -> Result<(), AccountError> {
        match Self::make_vault(folder, name) {
            Err(AccountError::NameTaken) => Ok(()),
            made => made,
        }
    }

    fn undo(error: &AccountError, folder: &Path, name: &str) {
        if matches!(error, AccountError::NotSaved(_)) {
            drop(fs::remove_dir(folder.join(name.trim())));
        }
    }
}
