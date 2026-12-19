use std::fs;

use sluice_files::{
    ClashRule, DiskSource, DriveRoot, FileError, TransferAction, TransferPlan, TransferProgress,
    TransferRunner, TrashBin,
};
use tempfile::TempDir;

const NOW: u64 = 1_800_000_000;

fn drive() -> (TempDir, DriveRoot) {
    let folder = TempDir::new().unwrap();
    fs::create_dir_all(folder.path().join("Photos").join("2026")).unwrap();
    fs::create_dir(folder.path().join("Backup")).unwrap();
    fs::write(folder.path().join("Photos").join("beach.jpg"), "jpg").unwrap();
    fs::write(
        folder.path().join("Photos").join("2026").join("snow.jpg"),
        "snow",
    )
    .unwrap();
    fs::write(folder.path().join("Backup").join("beach.jpg"), "old").unwrap();
    let root = DriveRoot::open(folder.path()).unwrap();
    (folder, root)
}

fn plan(
    root: &DriveRoot,
    paths: &[&str],
    to: &str,
    rule: ClashRule,
) -> Result<TransferPlan, FileError> {
    let sources = paths.iter().map(|path| root.item(path).unwrap()).collect();
    TransferPlan::make(sources, root.folder(to).unwrap(), rule)
}

fn run(root: &DriveRoot, action: TransferAction, plan: &TransferPlan) -> TransferProgress {
    let progress = TransferProgress::default();
    let runner = TransferRunner {
        root,
        source: &DiskSource,
        progress: &progress,
        now: NOW,
    };
    runner.run(action, plan).unwrap();
    progress
}

#[test]
fn clash_is_reported_by_name() {
    let (_folder, root) = drive();
    let result = plan(&root, &["Photos/beach.jpg"], "Backup", ClashRule::Ask);
    assert!(matches!(result, Err(FileError::Clash { names }) if names == ["beach.jpg"]));
}

#[test]
fn folder_cannot_go_inside_itself() {
    let (_folder, root) = drive();
    let result = plan(&root, &["Photos"], "Photos/2026", ClashRule::Ask);
    assert!(matches!(result, Err(FileError::IntoItself)));
}

#[test]
fn copy_of_a_folder_copies_inner_files() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos"], "Backup", ClashRule::Ask).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert_eq!(
        fs::read_to_string(folder.path().join("Backup/Photos/2026/snow.jpg")).unwrap(),
        "snow"
    );
}

#[test]
fn copy_keeps_the_source() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos"], "Backup", ClashRule::Ask).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert!(folder.path().join("Photos/beach.jpg").exists());
}

#[test]
fn copy_counts_its_bytes() {
    let (_folder, root) = drive();
    let plan = plan(&root, &["Photos"], "Backup", ClashRule::Ask).unwrap();
    let progress = run(&root, TransferAction::Copy, &plan);
    assert_eq!(progress.done_bytes(), 7);
}

#[test]
fn copy_leaves_no_part_folder() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos"], "Backup", ClashRule::Ask).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert!(!folder.path().join("Backup/.Photos.sluice-part").exists());
}

#[test]
fn move_takes_the_source_away() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/2026"], "Backup", ClashRule::Ask).unwrap();
    run(&root, TransferAction::Move, &plan);
    assert!(!folder.path().join("Photos/2026").exists());
}

#[test]
fn move_puts_the_item_in_the_folder() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/2026"], "Backup", ClashRule::Ask).unwrap();
    run(&root, TransferAction::Move, &plan);
    assert!(folder.path().join("Backup/2026/snow.jpg").exists());
}

#[test]
fn keep_both_picks_a_free_name() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/beach.jpg"], "Backup", ClashRule::KeepBoth).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert_eq!(
        fs::read_to_string(folder.path().join("Backup/beach 2.jpg")).unwrap(),
        "jpg"
    );
}

#[test]
fn skip_leaves_the_old_file() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/beach.jpg"], "Backup", ClashRule::Skip).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert_eq!(
        fs::read_to_string(folder.path().join("Backup/beach.jpg")).unwrap(),
        "old"
    );
}

#[test]
fn replace_writes_the_new_file() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/beach.jpg"], "Backup", ClashRule::Replace).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert_eq!(
        fs::read_to_string(folder.path().join("Backup/beach.jpg")).unwrap(),
        "jpg"
    );
}

#[test]
fn replace_sends_the_old_file_to_trash() {
    let (_folder, root) = drive();
    let plan = plan(&root, &["Photos/beach.jpg"], "Backup", ClashRule::Replace).unwrap();
    run(&root, TransferAction::Copy, &plan);
    assert_eq!(TrashBin::open(&root).list()[0].path, "Backup/beach.jpg");
}

#[test]
fn cancelled_copy_stops() {
    let (_folder, root) = drive();
    let plan = plan(&root, &["Photos"], "Backup", ClashRule::Ask).unwrap();
    let progress = TransferProgress::default();
    progress.cancel();
    let runner = TransferRunner {
        root: &root,
        source: &DiskSource,
        progress: &progress,
        now: NOW,
    };
    assert!(matches!(
        runner.run(TransferAction::Copy, &plan),
        Err(FileError::Cancelled)
    ));
}

#[test]
fn cancelled_copy_leaves_nothing_behind() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos"], "Backup", ClashRule::Ask).unwrap();
    let progress = TransferProgress::default();
    progress.cancel();
    let runner = TransferRunner {
        root: &root,
        source: &DiskSource,
        progress: &progress,
        now: NOW,
    };
    runner.run(TransferAction::Copy, &plan).ok();
    assert_eq!(
        fs::read_dir(folder.path().join("Backup")).unwrap().count(),
        1
    );
}
