use std::fs;

use sluice_files::{
    ClashRule, CopySource, DiskSource, DriveRoot, FileError, TransferAction, TransferPlan,
    TransferProgress, TransferRunner, TrashBin,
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
        from_share: false,
        make_way: &|_| Ok(()),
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
        from_share: false,
        make_way: &|_| Ok(()),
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
        from_share: false,
        make_way: &|_| Ok(()),
    };
    runner.run(TransferAction::Copy, &plan).ok();
    assert_eq!(
        fs::read_dir(folder.path().join("Backup")).unwrap().count(),
        1
    );
}

fn two_with_one_name() -> (TempDir, DriveRoot) {
    let (folder, root) = drive();
    for side in ["left", "right"] {
        fs::create_dir(folder.path().join(side)).unwrap();
        fs::write(folder.path().join(side).join("note.txt"), side).unwrap();
    }
    (folder, root)
}

const NOTES: [&str; 2] = ["left/note.txt", "right/note.txt"];

#[test]
fn two_sources_with_one_name_clash() {
    let (_folder, root) = two_with_one_name();
    let result = plan(&root, &NOTES, "Backup", ClashRule::Ask);
    assert!(matches!(result, Err(FileError::Clash { names }) if names == ["note.txt"]));
}

#[test]
fn two_sources_with_one_name_can_both_stay() {
    let (folder, root) = two_with_one_name();
    let plan = plan(&root, &NOTES, "Backup", ClashRule::KeepBoth).unwrap();
    run(&root, TransferAction::Move, &plan);
    let second = folder.path().join("Backup/note 2.txt");
    assert_eq!(fs::read_to_string(second).unwrap(), "right");
}

#[test]
fn the_first_of_two_sources_with_one_name_goes_to_trash_on_replace() {
    let (_folder, root) = two_with_one_name();
    let plan = plan(&root, &NOTES, "Backup", ClashRule::Replace).unwrap();
    run(&root, TransferAction::Move, &plan);
    assert_eq!(TrashBin::open(&root).list()[0].path, "Backup/note.txt");
}

#[test]
fn skip_leaves_the_second_source_with_the_same_name() {
    let (folder, root) = two_with_one_name();
    let plan = plan(&root, &NOTES, "Backup", ClashRule::Skip).unwrap();
    run(&root, TransferAction::Move, &plan);
    assert!(folder.path().join("right/note.txt").exists());
}

fn run_after_a_new_file_came(action: TransferAction) -> (TempDir, Result<usize, FileError>) {
    let (folder, root) = two_with_one_name();
    let plan = plan(&root, &NOTES[..1], "Backup", ClashRule::Ask).unwrap();
    fs::write(folder.path().join("Backup/note.txt"), "new").unwrap();
    let runner = TransferRunner {
        root: &root,
        source: &DiskSource,
        progress: &TransferProgress::default(),
        now: NOW,
        from_share: false,
        make_way: &|_| Ok(()),
    };
    let result = runner.run(action, &plan);
    (folder, result)
}

#[test]
fn a_copy_does_not_write_over_a_file_that_came_later() {
    let (folder, result) = run_after_a_new_file_came(TransferAction::Copy);
    assert!(matches!(result, Err(FileError::Clash { .. })));
    let kept = folder.path().join("Backup/note.txt");
    assert_eq!(fs::read_to_string(kept).unwrap(), "new");
}

#[test]
fn a_move_does_not_write_over_a_file_that_came_later() {
    let (folder, result) = run_after_a_new_file_came(TransferAction::Move);
    assert!(matches!(result, Err(FileError::Clash { .. })));
    let kept = folder.path().join("Backup/note.txt");
    assert_eq!(fs::read_to_string(kept).unwrap(), "new");
}

#[test]
fn an_item_cannot_replace_the_folder_it_is_in() {
    let (folder, root) = drive();
    fs::create_dir(folder.path().join("Photos/Photos")).unwrap();
    let result = plan(&root, &["Photos/Photos"], "", ClashRule::Replace);
    assert!(matches!(result, Err(FileError::HoldsItem)));
}

#[test]
fn the_largest_file_in_a_folder_is_found() {
    let (folder, _root) = drive();
    let photos = folder.path().join("Photos");
    assert_eq!(DiskSource.largest_of(&photos), 4);
}

#[test]
fn an_item_that_leaves_its_owner_goes_to_the_trash_of_the_owner() {
    let (_owner, from) = drive();
    let (_other, to) = drive();
    let sources = vec![from.item("Photos/beach.jpg").unwrap()];
    let plan = TransferPlan::make(sources, to.folder("").unwrap(), ClashRule::Ask).unwrap();
    let runner = TransferRunner {
        root: &to,
        source: &DiskSource,
        progress: &TransferProgress::default(),
        now: NOW,
        from_share: true,
        make_way: &|_| Ok(()),
    };
    runner.run(TransferAction::Move, &plan).unwrap();
    assert_eq!(TrashBin::open(&from).list()[0].path, "Photos/beach.jpg");
}

#[test]
fn a_cancelled_copy_does_not_touch_the_old_item_or_its_share() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/beach.jpg"], "Backup", ClashRule::Replace).unwrap();
    let progress = TransferProgress::default();
    progress.cancel();
    let runner = TransferRunner {
        root: &root,
        source: &DiskSource,
        progress: &progress,
        now: NOW,
        from_share: false,
        make_way: &|_| panic!("the share must stay"),
    };
    assert!(runner.run(TransferAction::Copy, &plan).is_err());
    let old = folder.path().join("Backup/beach.jpg");
    assert_eq!(fs::read_to_string(old).unwrap(), "old");
}

#[test]
fn a_move_leaves_no_work_files() {
    let (folder, root) = drive();
    let plan = plan(&root, &["Photos/2026"], "Backup", ClashRule::Ask).unwrap();
    run(&root, TransferAction::Move, &plan);
    let left = fs::read_dir(folder.path().join("Photos")).unwrap().count();
    assert_eq!(left, 1);
}
