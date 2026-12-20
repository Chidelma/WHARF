use std::fs;

use sluice_accounts::{AccountError, AccountStore, SignedIn};
use tempfile::TempDir;

const PASSWORD: &str = "correct horse";
const HOME: &str = "192.168.1.5";
const OFFICE: &str = "100.64.0.9";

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

    fn with_ada() -> (Self, String) {
        let fixture = Self::new();
        let token = fixture.add("Ada").unwrap();
        (fixture, token)
    }

    fn add(&self, name: &str) -> Result<String, AccountError> {
        self.store.create(name, PASSWORD, &|_| Ok(()))
    }

    fn reopened(&self) -> AccountStore {
        AccountStore::open(self.folder.path().join("accounts.json")).unwrap()
    }

    fn file(&self) -> String {
        fs::read_to_string(self.folder.path().join("accounts.json")).unwrap()
    }

    fn miss(&self, source: &str) -> AccountError {
        self.store.sign_in("Ada", "wrong word", source).unwrap_err()
    }
}

fn ada(admin: bool) -> Option<SignedIn> {
    Some(SignedIn {
        name: String::from("Ada"),
        admin,
        network: false,
    })
}

#[test]
fn a_new_person_is_signed_in() {
    let (fixture, token) = Fixture::with_ada();
    assert_eq!(fixture.store.signed_in(&token), ada(false));
}

#[test]
fn a_session_stays_after_a_restart() {
    let (fixture, token) = Fixture::with_ada();
    assert_eq!(fixture.reopened().signed_in(&token), ada(false));
}

#[test]
fn the_file_holds_no_password() {
    let (fixture, _) = Fixture::with_ada();
    assert!(!fixture.file().contains(PASSWORD));
}

#[test]
fn the_file_holds_no_session_token() {
    let (fixture, token) = Fixture::with_ada();
    assert!(!fixture.file().contains(&token));
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_file() {
    use std::os::unix::fs::PermissionsExt;
    let (fixture, _) = Fixture::with_ada();
    let details = fs::metadata(fixture.folder.path().join("accounts.json")).unwrap();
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
fn the_same_name_cannot_be_used_twice() {
    let (fixture, _) = Fixture::with_ada();
    assert_eq!(fixture.add("ADA"), Err(AccountError::NameTaken));
}

#[test]
fn a_short_password_is_refused() {
    let fixture = Fixture::new();
    let answer = fixture.store.create("Ada", "short", &|_| Ok(()));
    assert_eq!(answer, Err(AccountError::BadPassword));
}

#[test]
fn no_account_is_made_when_the_vault_cannot_be_made() {
    let fixture = Fixture::new();
    let answer = fixture
        .store
        .create("Ada", PASSWORD, &|_| Err(AccountError::NameTaken));
    assert_eq!(
        (answer, fixture.store.people()),
        (Err(AccountError::NameTaken), Vec::new())
    );
}

#[test]
fn signing_in_works_from_another_device() {
    let (fixture, _) = Fixture::with_ada();
    let token = fixture.store.sign_in("ada", PASSWORD, OFFICE).unwrap();
    assert_eq!(fixture.store.signed_in(&token), ada(false));
}

#[test]
fn a_wrong_password_is_refused() {
    let (fixture, _) = Fixture::with_ada();
    assert_eq!(fixture.miss(HOME), AccountError::WrongPassword);
}

#[test]
fn an_unknown_name_gives_the_same_answer_as_a_wrong_password() {
    let fixture = Fixture::new();
    assert_eq!(fixture.miss(HOME), AccountError::WrongPassword);
}

#[test]
fn five_wrong_passwords_make_the_person_wait() {
    let (fixture, _) = Fixture::with_ada();
    let answers: Vec<AccountError> = (0..6).map(|_| fixture.miss(HOME)).collect();
    assert_eq!(answers[5], AccountError::TooManyAttempts);
}

#[test]
fn wrong_passwords_do_not_lock_out_another_device() {
    let (fixture, _) = Fixture::with_ada();
    let misses: Vec<AccountError> = (0..6).map(|_| fixture.miss(HOME)).collect();
    let answer = fixture.store.sign_in("Ada", PASSWORD, OFFICE);
    assert_eq!((misses.len(), answer.is_ok()), (6, true));
}

#[test]
fn signing_out_ends_the_session() {
    let (fixture, token) = Fixture::with_ada();
    fixture.store.sign_out(&token).unwrap();
    assert_eq!(fixture.store.signed_in(&token), None);
}

#[test]
fn an_unknown_token_is_nobody() {
    let (fixture, _) = Fixture::with_ada();
    assert_eq!(fixture.store.signed_in("0000"), None);
}

#[test]
fn a_new_password_ends_the_old_sessions() {
    let (fixture, token) = Fixture::with_ada();
    let fresh = fixture
        .store
        .change_password("Ada", PASSWORD, "another word", HOME)
        .unwrap();
    assert_eq!(
        (
            fixture.store.signed_in(&token),
            fixture.store.signed_in(&fresh)
        ),
        (None, ada(false))
    );
}

#[test]
fn the_old_password_stops_working() {
    let (fixture, _) = Fixture::with_ada();
    fixture.store.set_password("Ada", "another word").unwrap();
    assert_eq!(
        fixture.store.sign_in("Ada", PASSWORD, HOME),
        Err(AccountError::WrongPassword)
    );
}

#[test]
fn a_new_password_needs_the_old_one() {
    let (fixture, _) = Fixture::with_ada();
    let answer = fixture
        .store
        .change_password("Ada", "wrong word", "another word", HOME);
    assert_eq!(answer, Err(AccountError::WrongPassword));
}

#[test]
fn a_person_can_become_an_admin() {
    let (fixture, token) = Fixture::with_ada();
    fixture.store.set_admin("Ada", true).unwrap();
    assert_eq!(fixture.store.signed_in(&token), ada(true));
}

#[test]
fn a_removed_person_is_signed_out() {
    let (fixture, token) = Fixture::with_ada();
    fixture.store.remove("Ada").unwrap();
    assert_eq!(fixture.store.signed_in(&token), None);
}

#[test]
fn a_person_with_the_name_of_a_removed_one_gets_no_old_session() {
    let (fixture, token) = Fixture::with_ada();
    fixture.store.remove("Ada").unwrap();
    fixture.add("Ada").unwrap();
    assert_eq!(fixture.store.signed_in(&token), None);
}

#[test]
fn removing_an_unknown_person_is_an_error() {
    let fixture = Fixture::new();
    assert_eq!(
        fixture.store.remove("Ada"),
        Err(AccountError::NoSuchAccount)
    );
}

fn visit(store: &AccountStore, name: &str) -> Result<SignedIn, AccountError> {
    store.from_network(name, &|_| Ok(()))
}

#[test]
fn the_first_visit_from_the_network_adds_the_person() {
    let fixture = Fixture::new();
    let person = visit(&fixture.store, "ada@example.com").unwrap();
    assert_eq!(person.name, "ada@example.com");
    assert!(person.network);
    assert_eq!(fixture.reopened().people(), vec![person]);
}

#[test]
fn the_second_visit_finds_the_same_person() {
    let fixture = Fixture::new();
    let first = visit(&fixture.store, "ada@example.com");
    assert_eq!(visit(&fixture.store, " Ada@Example.com"), first);
    assert_eq!(fixture.store.people().len(), 1);
}

#[test]
fn the_network_cannot_open_an_account_with_a_password() {
    let (fixture, _token) = Fixture::with_ada();
    let refused = visit(&fixture.store, "ada").unwrap_err();
    assert_eq!(refused, AccountError::HasPassword(String::from("Ada")));
}

#[test]
fn a_person_from_the_network_has_no_password() {
    let fixture = Fixture::new();
    drop(visit(&fixture.store, "ada"));
    let signed_in = fixture.store.sign_in("ada", "", HOME);
    assert_eq!(signed_in.unwrap_err(), AccountError::WrongPassword);
    let changed = fixture.store.set_password("ada", PASSWORD);
    assert_eq!(changed.unwrap_err(), AccountError::NoPassword);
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
