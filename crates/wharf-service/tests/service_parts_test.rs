use std::collections::BTreeSet;
use std::fs;

use tempfile::TempDir;
use wharf_service::{PairId, ServiceError, SettingsFile};

#[test]
fn the_first_pair_id_is_one() {
    assert_eq!(PairId::next(&BTreeSet::new()), "pair-1");
}

#[test]
fn a_pair_id_skips_used_ids() {
    let taken = BTreeSet::from(["pair-1".to_string(), "pair-2".to_string()]);
    assert_eq!(PairId::next(&taken), "pair-3");
}

#[test]
fn a_missing_settings_file_has_no_pairs() {
    let folder = TempDir::new().unwrap();
    assert!(
        SettingsFile::in_folder(folder.path())
            .load()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_settings_file_from_another_version_is_refused() {
    let folder = TempDir::new().unwrap();
    fs::write(
        folder.path().join("pairs.json"),
        "{\"version\":9,\"pairs\":[]}",
    )
    .unwrap();
    assert!(matches!(
        SettingsFile::in_folder(folder.path()).load(),
        Err(ServiceError::Settings(_))
    ));
}
