use std::collections::BTreeMap;

use sluice_accounts::{ShareBook, ShareLevel, SharePlace, ShareStore};
use tempfile::TempDir;

const DRIVE: &str = "drive-1";

fn place(path: &str) -> SharePlace {
    SharePlace::new("Ada", DRIVE, path)
}

fn with(name: &str, level: ShareLevel) -> BTreeMap<String, ShareLevel> {
    BTreeMap::from([(String::from(name), level)])
}

fn shared(path: &str) -> ShareBook {
    let mut book = ShareBook::default();
    book.set(&place(path), None, &with("Bea", ShareLevel::View));
    book
}

fn label_of(book: &ShareBook, path: &str) -> String {
    book.at(&place(path)).unwrap().label.clone()
}

fn paths_for(book: &ShareBook, name: &str) -> Vec<String> {
    let shares = book.shared_with(name, DRIVE);
    shares.into_iter().map(|share| share.place.path).collect()
}

#[test]
fn a_chosen_person_sees_the_item() {
    assert_eq!(paths_for(&shared("Trip"), "bea"), ["Trip"]);
}

#[test]
fn another_person_does_not_see_the_item() {
    assert!(paths_for(&shared("Trip"), "Cleo").is_empty());
}

#[test]
fn the_item_shows_only_on_its_own_drive() {
    assert!(shared("Trip").shared_with("Bea", "drive-2").is_empty());
}

#[test]
fn an_item_for_everyone_is_seen_by_all() {
    let mut book = ShareBook::default();
    book.set(&place("Trip"), Some(ShareLevel::View), &BTreeMap::new());
    assert_eq!(paths_for(&book, "Cleo"), ["Trip"]);
}

#[test]
fn the_owner_does_not_see_their_own_item_under_shared() {
    let mut book = ShareBook::default();
    book.set(&place("Trip"), Some(ShareLevel::View), &BTreeMap::new());
    assert!(paths_for(&book, "Ada").is_empty());
}

#[test]
fn the_higher_right_counts() {
    let mut book = ShareBook::default();
    let people = with("Bea", ShareLevel::Edit);
    book.set(&place("Trip"), Some(ShareLevel::View), &people);
    let share = book.at(&place("Trip")).unwrap();
    assert_eq!(
        (share.level_for("Bea"), share.level_for("Cleo")),
        (Some(ShareLevel::Edit), Some(ShareLevel::View))
    );
}

#[test]
fn a_change_keeps_the_id() {
    let mut book = shared("Trip");
    let id = book.shares[0].id.clone();
    book.set(&place("Trip"), None, &with("Bea", ShareLevel::Edit));
    assert_eq!((book.shares.len(), &book.shares[0].id), (1, &id));
}

#[test]
fn a_share_with_nobody_ends() {
    let mut book = shared("Trip");
    book.set(&place("Trip"), None, &BTreeMap::new());
    assert!(book.shares.is_empty());
}

#[test]
fn a_renamed_folder_keeps_the_shares_in_it() {
    let mut book = shared("Trip/day one.jpg");
    book.moved(&place("Trip"), &place("Summer"));
    assert_eq!(paths_for(&book, "Bea"), ["Summer/day one.jpg"]);
}

#[test]
fn a_folder_with_a_longer_name_does_not_move_along() {
    let mut book = shared("Trip 2");
    book.moved(&place("Trip"), &place("Summer"));
    assert_eq!(paths_for(&book, "Bea"), ["Trip 2"]);
}

#[test]
fn a_deleted_folder_ends_the_shares_in_it() {
    let mut book = shared("Trip/day one.jpg");
    book.gone(&place("Trip"));
    assert!(book.shares.is_empty());
}

#[test]
fn the_same_path_of_another_person_stays_shared() {
    let mut book = shared("Trip");
    book.gone(&SharePlace::new("Cleo", DRIVE, "Trip"));
    assert_eq!(book.shares.len(), 1);
}

#[test]
fn a_removed_owner_ends_their_shares() {
    let mut book = shared("Trip");
    book.forget("ADA");
    assert!(book.shares.is_empty());
}

#[test]
fn a_removed_person_loses_the_item() {
    let mut book = shared("Trip");
    book.forget("Bea");
    assert!(book.shares.is_empty());
}

#[test]
fn shares_are_still_there_after_a_restart() {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("shares.json");
    let store = ShareStore::open(path.clone()).unwrap();
    let people = with("Bea", ShareLevel::Edit);
    store
        .change(|book| book.set(&place("Trip"), None, &people))
        .unwrap();
    assert_eq!(ShareStore::open(path).unwrap().book(), store.book());
}

#[cfg(unix)]
#[test]
fn only_the_server_can_read_the_shares() {
    use std::os::unix::fs::PermissionsExt;
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("shares.json");
    let store = ShareStore::open(path.clone()).unwrap();
    let everyone = Some(ShareLevel::View);
    store
        .change(|book| book.set(&place("Trip"), everyone, &BTreeMap::new()))
        .unwrap();
    let mode = std::fs::metadata(path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn two_items_with_one_name_get_different_labels() {
    let mut book = shared("2025/Trip.zip");
    book.set(
        &place("2026/Trip.zip"),
        None,
        &with("Bea", ShareLevel::View),
    );
    assert_eq!(label_of(&book, "2025/Trip.zip"), "Trip.zip");
    assert_eq!(label_of(&book, "2026/Trip.zip"), "Trip 2.zip");
}

#[test]
fn a_renamed_item_gets_a_new_label() {
    let mut book = shared("Trip");
    book.moved(&place("Trip"), &place("Summer"));
    assert_eq!(label_of(&book, "Summer"), "Summer");
}

#[test]
fn an_item_in_a_renamed_folder_keeps_its_label() {
    let mut book = shared("Trip/day one.jpg");
    book.moved(&place("Trip"), &place("Summer"));
    assert_eq!(label_of(&book, "Summer/day one.jpg"), "day one.jpg");
}

#[test]
fn only_the_items_right_in_a_folder_are_marked_there() {
    let mut book = shared("Trip/day one.jpg");
    book.set(&place("Plans"), None, &with("Bea", ShareLevel::View));
    let names: Vec<String> = book
        .inside(&place(""))
        .iter()
        .map(|share| share.place.name().to_string())
        .collect();
    assert_eq!(names, ["Plans"]);
}

#[test]
fn a_name_in_other_letters_ends_the_share_too() {
    let mut book = shared("Docs/Plan.txt");
    book.gone(&place("docs/plan.txt"));
    assert!(book.shares.is_empty());
}

#[test]
fn a_name_written_with_other_accents_ends_the_share_too() {
    let mut book = shared("Caf\u{e9}");
    book.gone(&place("Cafe\u{301}"));
    assert!(book.shares.is_empty());
}

#[test]
fn a_new_item_with_the_name_in_other_letters_ends_the_old_share() {
    let mut book = shared("Plan.txt");
    book.make_way(Some(&place("Drafts/plan.txt")), &place("plan.txt"));
    assert!(book.shares.is_empty());
}

#[test]
fn a_share_stays_when_only_the_letters_of_its_name_change() {
    let mut book = shared("Plan.txt");
    book.moved(&place("Plan.txt"), &place("plan.txt"));
    assert_eq!(book.shares[0].place.path, "plan.txt");
}

#[test]
fn a_moved_item_never_takes_the_share_of_a_name_in_other_letters() {
    let mut book = shared("Plan.txt");
    book.moved(&place("plan.txt"), &place("Docs/plan.txt"));
    assert!(book.shares.is_empty());
}

#[test]
fn a_whole_vault_that_is_gone_ends_every_share_in_it() {
    let mut book = shared("Docs/Trip");
    book.gone(&place(""));
    assert!(book.shares.is_empty());
}

#[test]
fn a_greek_name_in_capital_letters_ends_the_share_too() {
    let mut book = shared("\u{3bf}\u{3b4}\u{3bf}\u{3c2}");
    book.gone(&place("\u{39f}\u{394}\u{39f}\u{3a3}"));
    assert!(book.shares.is_empty());
}
