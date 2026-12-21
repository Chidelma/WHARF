use std::fs;
use std::path::Path;
use std::sync::Mutex;

use tempfile::TempDir;
use wharf_core::{RecordFile, RelativePath};
use wharf_engine::{PassOptions, PassReport, RestorePass, SyncPair, SyncPass};
use wharf_local::{IgnoreRules, LocalRoot};
use wharf_s3::RemoteStore;
use wharf_test_server::TestServer;

struct Fixture {
    server: TestServer,
    old_drive: TempDir,
    new_drive: TempDir,
    data: TempDir,
}

impl Fixture {
    async fn start() -> Self {
        Self {
            server: TestServer::start().await,
            old_drive: TempDir::new().unwrap(),
            new_drive: TempDir::new().unwrap(),
            data: TempDir::new().unwrap(),
        }
    }

    fn pair_at(&self, drive: &Path) -> SyncPair {
        SyncPair::new(
            LocalRoot::new(drive),
            self.server.store(""),
            IgnoreRules::default(),
            RecordFile::new(self.data.path().join("sync-record.jsonl")),
        )
    }

    fn store(&self) -> RemoteStore {
        self.server.store("")
    }

    fn write_old(&self, relative: &str, text: &str) {
        let location = self.old_drive.path().join(relative);
        fs::create_dir_all(location.parent().unwrap()).unwrap();
        fs::write(location, text).unwrap();
    }

    fn read_new(&self, relative: &str) -> String {
        fs::read_to_string(self.new_drive.path().join(relative)).unwrap()
    }

    async fn back_up(&self) {
        SyncPass::run(
            &self.pair_at(self.old_drive.path()),
            &PassOptions::default(),
        )
        .await
        .unwrap();
    }

    async fn restore(&self) -> PassReport {
        RestorePass::run(
            &self.pair_at(self.new_drive.path()),
            &PassOptions::default(),
            &|_, _| {},
        )
        .await
        .unwrap()
    }
}

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restore_copies_the_backup_to_the_new_drive() {
    let fixture = Fixture::start().await;
    fixture.write_old("a.txt", "one");
    fixture.write_old("photos/2026/beach.txt", "sand");
    fixture.back_up().await;
    let report = fixture.restore().await;
    assert_eq!(report.restored, 2);
    assert_eq!(fixture.read_new("a.txt"), "one");
    assert_eq!(fixture.read_new("photos/2026/beach.txt"), "sand");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restore_leaves_out_the_deleted_area() {
    let fixture = Fixture::start().await;
    fixture.write_old("a.txt", "one");
    fixture.write_old("gone.txt", "old");
    fixture.back_up().await;
    fs::remove_file(fixture.old_drive.path().join("gone.txt")).unwrap();
    fixture.back_up().await;
    let report = fixture.restore().await;
    assert_eq!(report.restored, 1);
    assert!(!fixture.new_drive.path().join(".wharf-deleted").exists());
    assert!(!fixture.new_drive.path().join("gone.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn after_a_restore_the_next_pass_changes_nothing() {
    let fixture = Fixture::start().await;
    fixture.write_old("a.txt", "one");
    fixture.write_old("b.txt", "two");
    fixture.back_up().await;
    fixture.restore().await;
    let report = SyncPass::run(
        &fixture.pair_at(fixture.new_drive.path()),
        &PassOptions::default(),
    )
    .await
    .unwrap();
    assert_eq!(report, PassReport::default());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_restore_keeps_the_files_already_copied() {
    let fixture = Fixture::start().await;
    fixture.write_old("a.txt", "one");
    fixture.back_up().await;
    fixture.restore().await;
    fixture.store().delete(&path("a.txt")).await.unwrap();
    fixture
        .store()
        .put_text(&path("a.txt"), "two")
        .await
        .unwrap();
    fixture.restore().await;
    assert_eq!(fixture.read_new("a.txt"), "one");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restore_reports_its_progress() {
    let fixture = Fixture::start().await;
    fixture.write_old("a.txt", "one");
    fixture.write_old("b.txt", "two");
    fixture.back_up().await;
    let seen = Mutex::new(Vec::new());
    RestorePass::run(
        &fixture.pair_at(fixture.new_drive.path()),
        &PassOptions::default(),
        &|done, total| seen.lock().unwrap().push((done, total)),
    )
    .await
    .unwrap();
    assert_eq!(*seen.lock().unwrap(), vec![(0, 2), (1, 2), (2, 2)]);
}
