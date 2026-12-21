use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use tempfile::TempDir;
use wharf_core::{RecordFile, RelativePath};
use wharf_engine::{
    CalendarDay, ChangeKind, EngineError, FileChange, PassOptions, PassReport, SyncPair, SyncPass,
};
use wharf_local::{IgnoreRules, LocalRoot};
use wharf_s3::RemoteStore;
use wharf_test_server::TestServer;

struct Fixture {
    server: TestServer,
    folder: TempDir,
    data: TempDir,
}

impl Fixture {
    async fn start() -> Self {
        Self {
            server: TestServer::start().await,
            folder: TempDir::new().unwrap(),
            data: TempDir::new().unwrap(),
        }
    }

    fn pair(&self) -> SyncPair {
        self.pair_at(self.folder.path())
    }

    fn pair_at(&self, root: &Path) -> SyncPair {
        SyncPair::new(
            LocalRoot::new(root),
            self.store(),
            IgnoreRules::default(),
            RecordFile::new(self.data.path().join("sync-record.jsonl")),
        )
    }

    fn store(&self) -> RemoteStore {
        self.server.store("laptop")
    }

    fn local(&self, relative: &str) -> PathBuf {
        self.folder.path().join(relative)
    }

    fn write(&self, relative: &str, text: &str) {
        let location = self.local(relative);
        fs::create_dir_all(location.parent().unwrap()).unwrap();
        fs::write(&location, text).unwrap();
        let later = SystemTime::now() + Duration::from_secs(later_seconds(relative, text));
        File::options()
            .write(true)
            .open(&location)
            .unwrap()
            .set_modified(later)
            .unwrap();
    }

    async fn put_remote(&self, relative: &str, text: &str) {
        let scratch = TempDir::new().unwrap();
        let file = scratch.path().join("upload");
        fs::write(&file, text).unwrap();
        self.store().upload(&path(relative), &file).await.unwrap();
    }

    async fn read_remote(&self, relative: &str) -> Option<String> {
        self.store().read_text(&path(relative)).await.unwrap()
    }

    async fn sync(&self) -> PassReport {
        self.sync_on(TODAY).await
    }

    async fn sync_on(&self, days: i64) -> PassReport {
        SyncPass::run(&self.pair(), &options_on(days))
            .await
            .unwrap()
    }
}

const TODAY: i64 = 20_804;

fn options_on(days: i64) -> PassOptions {
    PassOptions {
        today: CalendarDay::from_days(days),
        ..PassOptions::default()
    }
}

fn later_seconds(relative: &str, text: &str) -> u64 {
    (relative.len() + text.len()) as u64
}

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_first_pass_uploads_the_drive() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.write("notes/b.txt", "two");
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 2);
    assert_eq!(
        fixture.read_remote("notes/b.txt").await.as_deref(),
        Some("two")
    );
    let mut changed: Vec<&str> = report
        .changes
        .iter()
        .map(|change| change.path.as_str())
        .collect();
    changed.sort_unstable();
    assert_eq!(changed, vec!["a.txt", "notes/b.txt"]);
    assert!(
        report
            .changes
            .iter()
            .all(|change| change.kind == ChangeKind::Uploaded)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_pass_changes_nothing() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    let report = fixture.sync().await;
    assert_eq!(report, PassReport::default());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_on_the_drive_is_uploaded() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fixture.write("a.txt", "one and more");
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 1);
    assert_eq!(
        fixture.read_remote("a.txt").await.as_deref(),
        Some("one and more")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_in_the_bucket_is_replaced_by_the_drive() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fixture.put_remote("a.txt", "changed elsewhere").await;
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 1);
    assert_eq!(fixture.read_remote("a.txt").await.as_deref(), Some("one"));
    assert!(fixture.local("a.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_object_deleted_from_the_bucket_is_uploaded_again() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fixture.store().delete(&path("a.txt")).await.unwrap();
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 1);
    assert_eq!(fixture.read_remote("a.txt").await.as_deref(), Some("one"));
}

#[tokio::test(flavor = "multi_thread")]
async fn objects_in_the_bucket_never_come_to_the_drive() {
    let fixture = Fixture::start().await;
    fixture.put_remote("photos/2026/beach.txt", "sand").await;
    fixture.sync().await;
    assert!(!fixture.local("photos").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_deleted_on_the_drive_moves_to_the_deleted_area() {
    let fixture = Fixture::start().await;
    fixture.write("old/a.txt", "one");
    fixture.sync().await;
    fs::remove_file(fixture.local("old/a.txt")).unwrap();
    let report = fixture.sync().await;
    assert_eq!(report.trashed, 1);
    assert_eq!(
        report.changes.iter().collect::<Vec<_>>(),
        vec![&FileChange {
            path: "old/a.txt".to_string(),
            kind: ChangeKind::Trashed,
        }]
    );
    assert_eq!(fixture.read_remote("old/a.txt").await, None);
    assert_eq!(
        fixture
            .read_remote(".wharf-deleted/2026-12-17/old/a.txt")
            .await
            .as_deref(),
        Some("one")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_object_that_is_not_on_the_drive_moves_to_the_deleted_area() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fixture.put_remote("stray.txt", "added elsewhere").await;
    let report = fixture.sync().await;
    assert_eq!(report.trashed, 1);
    assert_eq!(fixture.read_remote("stray.txt").await, None);
    assert!(!fixture.local("stray.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_deleted_area_is_kept_for_thirty_days() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fs::remove_file(fixture.local("a.txt")).unwrap();
    fixture.sync().await;
    let report = fixture.sync_on(TODAY + 30).await;
    assert_eq!(report.purged, 0);
    assert_eq!(
        fixture
            .read_remote(".wharf-deleted/2026-12-17/a.txt")
            .await
            .as_deref(),
        Some("one")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_deleted_area_is_emptied_after_thirty_days() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    fs::remove_file(fixture.local("a.txt")).unwrap();
    fixture.sync().await;
    let report = fixture.sync_on(TODAY + 31).await;
    assert_eq!(report.purged, 1);
    assert_eq!(
        fixture.read_remote(".wharf-deleted/2026-12-17/a.txt").await,
        None
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_file_on_both_sides_matches_without_a_transfer() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "same");
    fixture.put_remote("a.txt", "same").await;
    let report = fixture.sync().await;
    assert_eq!(report.matched, 1);
    assert_eq!(report.uploaded, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_different_object_at_the_first_pass_is_replaced_by_the_drive() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "mine");
    fixture.put_remote("a.txt", "theirs").await;
    let report = fixture.sync().await;
    assert_eq!(report.uploaded, 1);
    assert_eq!(fixture.read_remote("a.txt").await.as_deref(), Some("mine"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_drive_stops_the_pass_without_deleting() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    let unplugged = fixture.folder.path().join("unplugged");
    let result = SyncPass::run(&fixture.pair_at(&unplugged), &options_on(TODAY)).await;
    assert!(matches!(result, Err(EngineError::Scan(_))));
    assert_eq!(fixture.read_remote("a.txt").await.as_deref(), Some("one"));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_emptied_drive_trips_the_delete_guard() {
    let fixture = Fixture::start().await;
    for number in 0..25 {
        fixture.write(&format!("file-{number}.txt"), "x");
    }
    fixture.sync().await;
    for number in 0..25 {
        fs::remove_file(fixture.local(&format!("file-{number}.txt"))).unwrap();
    }
    let result = SyncPass::run(&fixture.pair(), &options_on(TODAY)).await;
    assert!(matches!(
        result,
        Err(EngineError::TooManyDeletes {
            count: 25,
            total: 25
        })
    ));
    assert_eq!(
        fixture.read_remote("file-3.txt").await.as_deref(),
        Some("x")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn allowed_mass_deletes_go_ahead() {
    let fixture = Fixture::start().await;
    for number in 0..25 {
        fixture.write(&format!("file-{number}.txt"), "x");
    }
    fixture.sync().await;
    for number in 0..25 {
        fs::remove_file(fixture.local(&format!("file-{number}.txt"))).unwrap();
    }
    let options = PassOptions {
        allow_mass_delete: true,
        ..options_on(TODAY)
    };
    let report = SyncPass::run(&fixture.pair(), &options).await.unwrap();
    assert_eq!(report.trashed, 25);
}

#[tokio::test(flavor = "multi_thread")]
async fn ignored_objects_in_the_bucket_are_left_alone() {
    let fixture = Fixture::start().await;
    fixture.put_remote("project/.git/HEAD", "ref").await;
    fixture.put_remote("photos/.DS_Store", "x").await;
    let report = fixture.sync().await;
    assert_eq!(report.trashed, 0);
    assert_eq!(
        fixture.read_remote("project/.git/HEAD").await.as_deref(),
        Some("ref")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_record_is_saved_after_a_pass() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.sync().await;
    let record = RecordFile::new(fixture.data.path().join("sync-record.jsonl"))
        .load()
        .unwrap();
    assert!(record.get(&path("a.txt")).is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_record_only_matches_again() {
    let fixture = Fixture::start().await;
    fixture.write("a.txt", "one");
    fixture.write("b.txt", "two");
    fixture.sync().await;
    fs::remove_file(fixture.data.path().join("sync-record.jsonl")).unwrap();
    let report = fixture.sync().await;
    assert_eq!(report.trashed + report.uploaded, 0);
    assert_eq!(report.matched, 2);
}
