use std::fs;

use sluice_accounts::{AccountError, AccountStore, SignedIn};
use tempfile::TempDir;

struct Fixture {
    folder: TempDir,
    store: AccountStore,
}

impl Fixture {
    fn new() -> Self {
        let folder = TempDir::new().unwrap();
        let store = AccountStore::open(folder.path().join("accounts.json")).unwrap();
        Self { folder, store }
    }

    fn with_ada() -> Self {
        let fixture = Self::new();
        fixture.visit("Ada").unwrap();
        fixture
    }

    fn visit(&self, name: &str) -> Result<SignedIn, AccountError> {
        self.store.from_network(name, &|_| Ok(()))
    }

    fn reopened(&self) -> AccountStore {
        AccountStore::open(self.path()).unwrap()
    }

    fn path(&self) -> std::path::PathBuf {
        self.folder.path().join("accounts.json")
    }
}

fn ada(admin: bool) -> Vec<SignedIn> {
    vec![SignedIn {
        name: String::from("Ada"),
        admin,
    }]
}

#[test]
fn the_first_visit_from_the_network_adds_the_person() {
    let fixture = Fixture::new();
    let person = fixture.visit("ada@example.com").unwrap();
    assert_eq!(person.name, "ada@example.com");
    assert_eq!(fixture.reopened().people(), vec![person]);
}

#[test]
fn the_second_visit_finds_the_same_person() {
    let fixture = Fixture::new();
    let first = fixture.visit("ada@example.com");
    assert_eq!(fixture.visit(" Ada@Example.com"), first);
    assert_eq!(fixture.store.people().len(), 1);
}

#[test]
fn a_person_with_a_password_from_before_comes_in_from_the_network() {
    let fixture = Fixture::new();
    let old = r#"{"accounts":[{"name":"Ada","password":"$argon2id$old","admin":false}],"sessions":[{"token":"t","name":"ada","ends_at":1}]}"#;
    fs::write(fixture.path(), old).unwrap();
    let store = fixture.reopened();
    assert_eq!(store.from_network("ada", &|_| Ok(())).unwrap().name, "Ada");
    store.set_admin("Ada", false).unwrap();
    let text = fs::read_to_string(fixture.path()).unwrap();
    assert!(!text.contains("argon2"));
    assert!(!text.contains("sessions"));
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_file() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::with_ada();
    let details = fs::metadata(fixture.path()).unwrap();
    assert_eq!(details.permissions().mode() & 0o777, 0o600);
}

#[test]
fn a_broken_file_is_an_error() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("accounts.json");
    fs::write(&path, "not json").unwrap();
    assert!(AccountStore::open(path).is_err());
}

#[test]
fn a_person_can_become_an_admin() {
    let fixture = Fixture::with_ada();
    fixture.store.set_admin("Ada", true).unwrap();
    assert_eq!(fixture.reopened().people(), ada(true));
}

#[test]
fn a_removed_person_is_gone_and_comes_back_on_the_next_visit() {
    let fixture = Fixture::with_ada();
    fixture.store.set_admin("Ada", true).unwrap();
    fixture.store.remove("Ada").unwrap();
    assert!(fixture.store.people().is_empty());
    fixture.visit("Ada").unwrap();
    assert_eq!(fixture.store.people(), ada(false));
}

#[test]
fn removing_an_unknown_person_is_an_error() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.store.remove("Ada"),
        Err(AccountError::NoSuchAccount)
    );
}

#[test]
fn a_name_that_cannot_be_a_folder_is_refused() {
    let fixture = Fixture::new();
    let refused = fixture.visit("../ada").unwrap_err();
    assert!(matches!(refused, AccountError::BadNetworkName(_)));
}

#[test]
fn a_person_is_not_added_when_the_vault_cannot_be_made() {
    let fixture = Fixture::new();
    let broken = AccountError::NotSaved(String::from("full"));
    let visit = fixture.store.from_network("ada", &|_| {
        Err(AccountError::NotSaved(String::from("full")))
    });
    assert_eq!(visit.unwrap_err(), broken);
    assert!(fixture.store.people().is_empty());
}
