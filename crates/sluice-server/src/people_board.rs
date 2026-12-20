use std::path::PathBuf;

use sluice_accounts::{AccountError, AccountName, AccountStore, ShareStore, SignedIn};

use crate::{BrowseError, PersonView, VaultFolder, VaultKey, Visitor};

pub struct PeopleBoard {
    accounts: AccountStore,
    shares: ShareStore,
}

impl PeopleBoard {
    pub fn new(accounts: AccountStore, shares: ShareStore) -> Self {
        Self { accounts, shares }
    }

    pub fn accounts(&self) -> &AccountStore {
        &self.accounts
    }

    pub fn shares(&self) -> &ShareStore {
        &self.shares
    }

    pub fn join(
        &self,
        name: &str,
        password: &str,
        drives: &[PathBuf],
        known: &[PathBuf],
    ) -> Result<String, BrowseError> {
        self.accounts
            .create(name, password, &|name| {
                VaultFolder::check_unused(known, name)?;
                VaultFolder::make_new(drives, name)
            })
            .inspect_err(|error| Self::undo(error, drives, name))
            .map_err(BrowseError::from)
    }

    pub fn network_visitor(&self, name: &str, drives: &[PathBuf]) -> Result<Visitor, BrowseError> {
        let person = self.accounts.from_network(name, &|name| {
            drives
                .iter()
                .try_for_each(|drive| VaultFolder::open(drive, name))
        })?;
        Ok(Self::visitor_of(person.name, person.admin))
    }

    pub fn has_admin(&self) -> bool {
        self.accounts.people().iter().any(|person| person.admin)
    }

    pub fn is_from_network(&self, name: &str) -> bool {
        self.person(&VaultKey::of(name))
            .is_some_and(|person| person.network)
    }

    pub fn visitor(&self, token: &str) -> Option<Visitor> {
        let person = self.accounts.signed_in(token)?;
        Some(Self::visitor_of(person.name, person.admin))
    }

    pub fn full_name(&self, name: &str) -> Option<String> {
        let mut people = self.accounts.people().into_iter();
        people
            .find(|person| AccountName::same(&person.name, name))
            .map(|person| person.name)
    }

    pub fn views(&self) -> Vec<PersonView> {
        let people = self.accounts.people();
        people.into_iter().map(Self::person_view).collect()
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
        self.shares.change(|book| book.forget(&name))?;
        Ok(self.accounts.remove(&name)?)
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

    fn visitor_of(name: String, admin: bool) -> Visitor {
        match admin {
            true => Visitor::Admin { name: Some(name) },
            false => Visitor::Person {
                vault: VaultKey::of(&name),
                name,
            },
        }
    }

    fn undo(error: &AccountError, drives: &[PathBuf], name: &str) {
        if matches!(error, AccountError::NotSaved(_)) {
            VaultFolder::take_back(drives, name.trim());
        }
    }
}
