use std::net::IpAddr;
use std::path::PathBuf;

use sluice_accounts::{AddressRange, App, AppStore};

fn ranges(texts: &[&str]) -> Vec<AddressRange> {
    texts
        .iter()
        .map(|text| AddressRange::parse(text).unwrap())
        .collect()
}

fn added(allow: &[&str]) -> (AppStore, App) {
    let store = AppStore::default();
    let drive = PathBuf::from("/drive");
    let app = store
        .add("photos", drive, ranges(allow), &|_| Ok(()))
        .ok()
        .unwrap();
    (store, app)
}

fn address(text: &str) -> IpAddr {
    text.parse().unwrap()
}

#[test]
fn a_group_without_addresses_is_refused_everywhere() {
    let (_, app) = added(&[]);
    assert!(!app.admits(address("10.42.0.7")));
    assert!(!app.admits(address("127.0.0.1")));
}

#[test]
fn a_group_admits_its_network_only() {
    let (_, app) = added(&["10.42.0.0/16"]);
    assert!(app.admits(address("10.42.0.7")));
    assert!(app.admits(address("::ffff:10.42.0.7")));
    assert!(!app.admits(address("10.43.0.7")));
}

#[test]
fn any_listed_address_admits() {
    let (_, app) = added(&["10.42.0.0/16", "192.168.1.5"]);
    assert!(app.admits(address("192.168.1.5")));
    assert!(!app.admits(address("192.168.1.6")));
}

#[test]
fn new_addresses_replace_the_old_ones() {
    let (store, _) = added(&["10.42.0.0/16"]);
    store.set_allow("photos", ranges(&["192.168.1.5"])).unwrap();
    let app = store.book().apps.remove(0);
    assert!(app.admits(address("192.168.1.5")));
    assert!(!app.admits(address("10.42.0.7")));
}

#[test]
fn addresses_of_an_unknown_app_cannot_change() {
    let store = AppStore::default();
    assert!(store.set_allow("nobody", Vec::new()).is_err());
}

#[test]
fn an_old_file_with_security_groups_still_opens() {
    let text = r#"{"apps":[{"name":"photos","drive":"/d","access_key":"A","secret_key":"S","groups":["pods"]}],"groups":[{"name":"pods","rules":[]}]}"#;
    let book: sluice_accounts::AppBook = serde_json::from_str(text).unwrap();
    assert!(book.apps[0].allow.is_empty());
}
