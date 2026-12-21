use std::path::PathBuf;

use tempfile::TempDir;
use wharf_accounts::{AccountError, AppStore, KeyLimit};

fn store_with_app() -> AppStore {
    let store = AppStore::default();
    store
        .add(
            "terrakube",
            PathBuf::from("/drive"),
            Vec::new(),
            &|_| Ok(()),
        )
        .ok()
        .unwrap();
    store
}

fn reader(prefix: &str) -> KeyLimit {
    KeyLimit {
        prefix: String::from(prefix),
        read_only: true,
    }
}

#[test]
fn a_limited_key_is_found_with_its_own_secret_and_limit() {
    let store = store_with_app();
    let key = store
        .add_key("terrakube", "backup", reader("tfstate/one/"))
        .unwrap();
    let pass = store.pass_for(&key.access_key).unwrap();
    assert_eq!(pass.app.name, "terrakube");
    assert_eq!(pass.secret_key, key.secret_key);
    assert_eq!(pass.limit, reader("tfstate/one/"));
}

#[test]
fn the_main_key_has_no_limit() {
    let store = store_with_app();
    let app = store.with_key(&store.book().apps[0].access_key).unwrap();
    let pass = store.pass_for(&app.access_key).unwrap();
    assert_eq!(pass.limit, KeyLimit::default());
    assert_eq!(pass.secret_key, app.secret_key);
}

#[test]
fn a_limited_key_does_not_open_the_main_lookup() {
    let store = store_with_app();
    let key = store.add_key("terrakube", "backup", reader("")).unwrap();
    assert!(store.with_key(&key.access_key).is_none());
}

#[test]
fn a_key_name_is_used_once_per_group() {
    let store = store_with_app();
    store.add_key("terrakube", "backup", reader("")).unwrap();
    let again = store.add_key("terrakube", "backup", reader(""));
    assert_eq!(again.err().unwrap(), AccountError::NameTaken);
}

#[test]
fn a_key_cannot_take_the_name_of_its_group() {
    let store = store_with_app();
    let same = store.add_key("terrakube", "terrakube", reader(""));
    assert_eq!(same.err().unwrap(), AccountError::NameTaken);
}

#[test]
fn a_key_needs_a_group() {
    let store = store_with_app();
    let missing = store.add_key("photos", "backup", reader(""));
    assert_eq!(missing.err().unwrap(), AccountError::NoSuchApp);
}

#[test]
fn a_key_name_follows_the_app_name_rules() {
    let store = store_with_app();
    let bad = store.add_key("terrakube", "Backup", reader(""));
    assert_eq!(bad.err().unwrap(), AccountError::BadAppName);
}

#[test]
fn a_prefix_that_climbs_out_is_refused() {
    let store = store_with_app();
    let bad = store.add_key("terrakube", "backup", reader("tfstate/../"));
    assert_eq!(bad.err().unwrap(), AccountError::BadPrefix);
}

#[test]
fn a_prefix_that_starts_with_a_slash_is_refused() {
    let store = store_with_app();
    let bad = store.add_key("terrakube", "backup", reader("/tfstate/"));
    assert_eq!(bad.err().unwrap(), AccountError::BadPrefix);
}

#[test]
fn a_prefix_with_a_backslash_is_refused() {
    let store = store_with_app();
    let bad = store.add_key("terrakube", "backup", reader("tf\\state/"));
    assert_eq!(bad.err().unwrap(), AccountError::BadPrefix);
}

#[test]
fn a_removed_key_stops_working() {
    let store = store_with_app();
    let key = store.add_key("terrakube", "backup", reader("")).unwrap();
    store.remove_key("terrakube", "backup").unwrap();
    assert!(store.pass_for(&key.access_key).is_none());
}

#[test]
fn removing_a_missing_key_says_so() {
    let store = store_with_app();
    let missing = store.remove_key("terrakube", "backup");
    assert_eq!(missing.err().unwrap(), AccountError::NoSuchKey);
}

#[test]
fn limited_keys_are_kept_in_the_file() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("apps.json");
    let store = AppStore::open(path.clone()).unwrap();
    store
        .add("tachyon", PathBuf::from("/drive"), Vec::new(), &|_| Ok(()))
        .ok()
        .unwrap();
    let write = KeyLimit {
        prefix: String::from("staging/"),
        read_only: false,
    };
    let key = store
        .add_key("tachyon", "tachyon-staging", write.clone())
        .unwrap();
    let again = AppStore::open(path).unwrap();
    assert_eq!(again.pass_for(&key.access_key).unwrap().limit, write);
}

#[test]
fn an_old_file_without_keys_still_loads() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("apps.json");
    let old = r#"{"apps":[{"name":"photos","drive":"/drive","access_key":"WHABC","secret_key":"s","allow":[]}]}"#;
    std::fs::write(&path, old).unwrap();
    let store = AppStore::open(path).unwrap();
    assert!(store.book().apps[0].keys.is_empty());
}

#[test]
fn a_limit_allows_keys_inside_its_prefix_only() {
    let limit = reader("production/");
    assert!(limit.allows_key("production/a.txt"));
    assert!(!limit.allows_key("staging/a.txt"));
    assert!(!limit.allows_key("production"));
}

#[test]
fn a_read_only_limit_refuses_writes() {
    assert!(!reader("").allows_writes());
    assert!(KeyLimit::default().allows_writes());
}
