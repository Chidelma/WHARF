use std::path::PathBuf;

use sluice_accounts::{AccountError, App, AppName, AppStore};
use tempfile::TempDir;

fn add(store: &AppStore, name: &str) -> App {
    store
        .add(name, PathBuf::from("/drive"), Vec::new(), &|_| Ok(()))
        .ok()
        .unwrap()
}

fn problem<T>(result: Result<T, AccountError>) -> AccountError {
    result.err().unwrap()
}

#[test]
fn a_name_for_a_bucket_is_fine() {
    assert_eq!(AppName::check(" photo-app2 ").unwrap(), "photo-app2");
}

#[test]
fn a_name_with_capitals_is_refused() {
    assert_eq!(problem(AppName::check("Photos")), AccountError::BadAppName);
}

#[test]
fn a_name_with_a_slash_is_refused() {
    assert_eq!(problem(AppName::check("a/../b")), AccountError::BadAppName);
}

#[test]
fn a_short_name_is_refused() {
    assert_eq!(problem(AppName::check("ab")), AccountError::BadAppName);
}

#[test]
fn a_long_name_is_refused() {
    let name = "a".repeat(33);
    assert_eq!(problem(AppName::check(&name)), AccountError::BadAppName);
}

#[test]
fn a_name_that_starts_with_a_dash_is_refused() {
    assert_eq!(problem(AppName::check("-app")), AccountError::BadAppName);
}

#[test]
fn a_device_name_is_refused() {
    assert_eq!(problem(AppName::check("con")), AccountError::BadAppName);
}

#[test]
fn a_new_app_is_found_by_its_key() {
    let store = AppStore::default();
    let app = add(&store, "photos");
    assert_eq!(store.with_key(&app.access_key).unwrap().name, "photos");
    assert_eq!(app.access_key.len(), 20);
    assert_eq!(app.secret_key.len(), 64);
}

#[test]
fn two_apps_get_different_keys() {
    let store = AppStore::default();
    let (first, second) = (add(&store, "first"), add(&store, "second"));
    assert_ne!(first.access_key, second.access_key);
    assert_ne!(first.secret_key, second.secret_key);
}

#[test]
fn a_used_name_is_refused() {
    let store = AppStore::default();
    add(&store, "photos");
    let again = store.add("photos", PathBuf::from("/other"), Vec::new(), &|_| Ok(()));
    assert_eq!(problem(again), AccountError::NameTaken);
}

#[test]
fn an_app_without_a_folder_is_not_kept() {
    let store = AppStore::default();
    let failed = store.add("photos", PathBuf::from("/drive"), Vec::new(), &|name| {
        Err(AccountError::AppFolderInUse(name.to_string()))
    });
    assert!(failed.is_err());
    assert!(store.book().apps.is_empty());
}

#[test]
fn a_new_key_ends_the_old_key() {
    let store = AppStore::default();
    let old = add(&store, "photos");
    let new = store.renew_key("photos").ok().unwrap();
    assert!(store.with_key(&old.access_key).is_none());
    assert!(store.with_key(&new.access_key).is_some());
    assert_ne!(old.secret_key, new.secret_key);
}

#[test]
fn limits_are_kept_with_the_app() {
    let store = AppStore::default();
    add(&store, "photos");
    store.set_limits("photos", Some(5), Some(9)).unwrap();
    let app = store.book().apps.remove(0);
    assert_eq!((app.file_bytes, app.space_bytes), (Some(5), Some(9)));
}

#[test]
fn a_removed_app_has_no_key() {
    let store = AppStore::default();
    let app = add(&store, "photos");
    store.remove("photos").unwrap();
    assert!(store.with_key(&app.access_key).is_none());
}

#[test]
fn removing_an_unknown_app_is_an_error() {
    let removed = AppStore::default().remove("photos");
    assert_eq!(problem(removed), AccountError::NoSuchApp);
}

#[test]
fn apps_stay_after_a_restart() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("apps.json");
    let app = add(&AppStore::open(path.clone()).unwrap(), "photos");
    let again = AppStore::open(path).unwrap();
    assert!(again.with_key(&app.access_key).unwrap().secret_key == app.secret_key);
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_keys() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("apps.json");
    add(&AppStore::open(path.clone()).unwrap(), "photos");
    let mode = fs::metadata(path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}
