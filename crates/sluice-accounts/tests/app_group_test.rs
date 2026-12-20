use std::net::IpAddr;
use std::path::PathBuf;

use sluice_accounts::{AccountError, AddressRange, App, AppStore, GroupRule};
use tempfile::TempDir;

const PORT: u16 = 9000;

struct Fixture {
    store: AppStore,
}

impl Fixture {
    fn new() -> Self {
        let store = AppStore::default();
        store
            .save_group("pods", vec![Self::rule("10.42.0.0/16")])
            .unwrap();
        store
            .save_group("nas", vec![Self::rule("192.168.1.5")])
            .unwrap();
        Self { store }
    }

    fn rule(from: &str) -> GroupRule {
        GroupRule {
            from: AddressRange::parse(from).unwrap(),
            port: PORT,
        }
    }

    fn add(&self, groups: &[&str]) -> Result<App, AccountError> {
        let groups: Vec<String> = groups.iter().map(|name| name.to_string()).collect();
        let drive = PathBuf::from("/drive");
        self.store.add("photos", drive, &groups, &|_| Ok(()))
    }

    fn admits(&self, address: &str, port: u16) -> bool {
        let app = self.store.book().apps.remove(0);
        let address: IpAddr = address.parse().unwrap();
        self.store.admits(&app, address, port)
    }
}

#[test]
fn an_app_without_a_group_is_refused_everywhere() {
    let fixture = Fixture::new();
    drop(fixture.add(&[]));
    assert!(!fixture.admits("10.42.0.7", PORT));
    assert!(!fixture.admits("127.0.0.1", PORT));
}

#[test]
fn a_group_admits_its_network_only() {
    let fixture = Fixture::new();
    drop(fixture.add(&["pods"]));
    assert!(fixture.admits("10.42.0.7", PORT));
    assert!(fixture.admits("::ffff:10.42.0.7", PORT));
    assert!(!fixture.admits("10.43.0.7", PORT));
    assert!(!fixture.admits("192.168.1.5", PORT));
}

#[test]
fn a_rule_is_for_one_port() {
    let fixture = Fixture::new();
    drop(fixture.add(&["pods"]));
    assert!(!fixture.admits("10.42.0.7", 9001));
}

#[test]
fn one_of_two_groups_is_enough() {
    let fixture = Fixture::new();
    drop(fixture.add(&["pods", "nas"]));
    assert!(fixture.admits("10.42.0.7", PORT));
    assert!(fixture.admits("192.168.1.5", PORT));
}

#[test]
fn an_unknown_group_is_not_attached() {
    let fixture = Fixture::new();
    let problem = fixture.add(&["pods", "other"]).err().unwrap();
    assert_eq!(problem, AccountError::NoSuchGroup(String::from("other")));
    assert!(fixture.store.book().apps.is_empty());
}

#[test]
fn saving_a_group_again_replaces_its_rules() {
    let fixture = Fixture::new();
    drop(fixture.add(&["pods"]));
    let rules = vec![Fixture::rule("10.50.0.0/16")];
    fixture.store.save_group("pods", rules).unwrap();
    assert!(!fixture.admits("10.42.0.7", PORT));
    assert!(fixture.admits("10.50.0.7", PORT));
    assert_eq!(fixture.store.book().groups.len(), 2);
}

#[test]
fn a_group_in_use_is_not_removed() {
    let fixture = Fixture::new();
    drop(fixture.add(&["pods"]));
    let problem = fixture.store.remove_group("pods").unwrap_err();
    assert!(problem.to_string().contains("pods: photos"));
    fixture.store.set_groups("photos", &[]).unwrap();
    fixture.store.remove_group("pods").unwrap();
    assert!(fixture.store.book().group("pods").is_none());
}

#[test]
fn an_unknown_group_cannot_be_removed() {
    let problem = Fixture::new().store.remove_group("other").unwrap_err();
    assert_eq!(problem, AccountError::NoSuchGroup(String::from("other")));
}

#[test]
fn a_bad_group_name_is_refused() {
    let problem = Fixture::new().store.save_group("A b", Vec::new());
    assert_eq!(problem.unwrap_err(), AccountError::BadGroupName);
}

#[test]
fn groups_are_kept_in_the_file() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("apps.json");
    let store = AppStore::open(path.clone()).unwrap();
    store
        .save_group("pods", vec![Fixture::rule("10.42.0.0/16")])
        .unwrap();
    let again = AppStore::open(path).unwrap().book();
    assert_eq!(again.groups, store.book().groups);
}
