use std::fs;

use sluice_accounts::{KeyScope, KeyStore};
use tempfile::TempDir;

#[test]
fn a_key_is_known_by_its_text_and_survives_a_restart() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("keys.json");
    let key = KeyStore::open(path.clone())
        .unwrap()
        .add("claude", KeyScope::Apps, 7)
        .unwrap();
    let store = KeyStore::open(path).unwrap();
    assert_eq!(store.scope_of(&key), Some(KeyScope::Apps));
    assert_eq!(store.scope_of("sluice_other"), None);
    assert_eq!(store.keys()[0].made_at, 7);
}

#[test]
fn the_file_never_holds_the_key_itself() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("keys.json");
    let store = KeyStore::open(path.clone()).unwrap();
    let key = store.add("claude", KeyScope::Everything, 0).unwrap();
    assert!(key.starts_with(KeyStore::START));
    assert!(!fs::read_to_string(path).unwrap().contains(&key));
}

#[test]
fn a_removed_key_is_not_known_any_more() {
    let store = KeyStore::default();
    let key = store.add("claude", KeyScope::Apps, 0).unwrap();
    store.remove("claude").unwrap();
    assert_eq!(store.scope_of(&key), None);
    assert!(store.remove("claude").is_err());
}

#[test]
fn two_keys_never_have_the_same_name() {
    let store = KeyStore::default();
    store.add("claude", KeyScope::Apps, 0).unwrap();
    assert!(store.add("claude", KeyScope::Everything, 0).is_err());
}

#[test]
fn a_name_is_plain() {
    let error = KeyStore::default()
        .add("My Key", KeyScope::Apps, 0)
        .unwrap_err();
    assert!(error.to_string().contains("admin key"));
}
