use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use tempfile::TempDir;
use wharf_core::{LocalFile, RelativePath};
use wharf_local::{IgnoreRules, LocalRoot, ScanError};

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

fn write(root: &Path, relative: &str, text: &str) {
    let location = root.join(relative);
    fs::create_dir_all(location.parent().unwrap()).unwrap();
    fs::write(location, text).unwrap();
}

fn scanned_paths(root: &Path, rules: &IgnoreRules) -> Vec<String> {
    LocalRoot::new(root)
        .scan(rules)
        .unwrap()
        .files
        .keys()
        .map(|path| path.as_str().to_string())
        .collect()
}

#[test]
fn a_scan_finds_nested_files() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), "a.txt", "1");
    write(folder.path(), "photos/2026/beach.jpg", "22");
    assert_eq!(
        scanned_paths(folder.path(), &IgnoreRules::default()),
        vec!["a.txt", "photos/2026/beach.jpg"]
    );
}

#[test]
fn a_scan_reports_the_size() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), "a.txt", "hello");
    let scan = LocalRoot::new(folder.path())
        .scan(&IgnoreRules::default())
        .unwrap();
    assert_eq!(scan.files[&path("a.txt")].size, 5);
}

#[test]
fn a_scan_reports_the_modified_time() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), "a.txt", "hello");
    let file = File::options()
        .write(true)
        .open(folder.path().join("a.txt"))
        .unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_millis(1_700_000_000_123))
        .unwrap();
    let scan = LocalRoot::new(folder.path())
        .scan(&IgnoreRules::default())
        .unwrap();
    assert_eq!(
        scan.files[&path("a.txt")].modified_millis,
        1_700_000_000_123
    );
}

#[test]
fn empty_folders_are_not_listed() {
    let folder = TempDir::new().unwrap();
    fs::create_dir_all(folder.path().join("empty/inner")).unwrap();
    assert!(scanned_paths(folder.path(), &IgnoreRules::default()).is_empty());
}

#[test]
fn default_rules_skip_rebuildable_and_system_files() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), "project/.git/HEAD", "x");
    write(folder.path(), "project/node_modules/lib/index.js", "x");
    write(folder.path(), ".DS_Store", "x");
    write(folder.path(), "docs/~$report.docx", "x");
    write(folder.path(), "docs/report.docx.wharf-part", "x");
    write(folder.path(), "project/main.rs", "x");
    assert_eq!(
        scanned_paths(folder.path(), &IgnoreRules::default()),
        vec!["project/main.rs"]
    );
}

#[test]
fn empty_rules_skip_nothing() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), ".git/HEAD", "x");
    assert_eq!(
        scanned_paths(folder.path(), &IgnoreRules::empty()),
        vec![".git/HEAD"]
    );
}

#[test]
fn an_added_name_is_skipped() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), "target/debug/app", "x");
    write(folder.path(), "src/main.rs", "x");
    let mut rules = IgnoreRules::default();
    rules.add_name("target");
    assert_eq!(scanned_paths(folder.path(), &rules), vec!["src/main.rs"]);
}

#[test]
fn a_missing_root_is_an_error() {
    let folder = TempDir::new().unwrap();
    let result = LocalRoot::new(&folder.path().join("missing")).scan(&IgnoreRules::default());
    assert!(matches!(result, Err(ScanError::Root { .. })));
}

#[test]
fn path_of_joins_each_part() {
    let root = LocalRoot::new(Path::new("base"));
    assert_eq!(
        root.path_of(&path("a/b.txt")),
        Path::new("base").join("a").join("b.txt")
    );
}

#[test]
fn stat_of_a_file_matches_the_scan() {
    let folder = TempDir::new().unwrap();
    write(folder.path(), "a/b.txt", "hello");
    let root = LocalRoot::new(folder.path());
    let scanned: LocalFile =
        root.scan(&IgnoreRules::default()).unwrap().files[&path("a/b.txt")].clone();
    assert_eq!(root.stat(&path("a/b.txt")).unwrap(), Some(scanned));
}

#[test]
fn stat_of_a_missing_file_is_none() {
    let folder = TempDir::new().unwrap();
    assert_eq!(
        LocalRoot::new(folder.path())
            .stat(&path("missing.txt"))
            .unwrap(),
        None
    );
}

#[test]
fn stat_of_a_folder_is_none() {
    let folder = TempDir::new().unwrap();
    fs::create_dir(folder.path().join("inner")).unwrap();
    assert_eq!(
        LocalRoot::new(folder.path()).stat(&path("inner")).unwrap(),
        None
    );
}

#[test]
fn an_excel_temporary_file_is_skipped_but_a_folder_with_that_name_is_read() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "A1B2C3D4", "x");
    write(root.path(), "B2C3D4E5/report.xlsx", "x");
    assert_eq!(
        scanned_paths(root.path(), &IgnoreRules::default()),
        vec!["B2C3D4E5/report.xlsx".to_string()]
    );
}
