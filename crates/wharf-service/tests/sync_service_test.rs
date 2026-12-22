use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use tempfile::TempDir;
use tokio::runtime::Runtime;
use wharf_core::RelativePath;
use wharf_s3::AwsFiles;
use wharf_service::{
    AnyFolder, BucketState, ChangeKind, DriveMarker, PairSetup, PairState, PairStatus, RestoreMark,
    ServiceError, SettingsFile, SyncService,
};
use wharf_test_server::TestServer;

struct Fixture {
    runtime: Runtime,
    server: TestServer,
    folder: TempDir,
    data: TempDir,
    aws: TempDir,
}

impl Fixture {
    const GOOD: &'static str = "good";
    const WRONG: &'static str = "wrong";

    fn write_credentials(&self, profiles: &[(&str, &str)]) {
        TestServer::write_profiles(self.aws.path(), profiles);
    }

    fn start() -> Self {
        let runtime = Runtime::new().unwrap();
        let server = runtime.block_on(TestServer::start());
        let fixture = Self {
            runtime,
            server,
            folder: TempDir::new().unwrap(),
            data: TempDir::new().unwrap(),
            aws: TempDir::new().unwrap(),
        };
        fixture.write_credentials(&[
            (Self::GOOD, TestServer::SECRET),
            (Self::WRONG, "wrong-secret"),
        ]);
        fixture
    }

    fn open(&self) -> SyncService {
        SyncService::open(
            self.data.path(),
            AwsFiles::in_folder(self.aws.path()),
            Arc::new(AnyFolder),
        )
        .unwrap()
    }

    fn setup(&self, folder: &Path, profile: &str) -> PairSetup {
        PairSetup {
            name: "Documents".to_string(),
            drive: folder.display().to_string(),
            endpoint: self.server.endpoint.clone(),
            region: "us-east-1".to_string(),
            bucket: TestServer::BUCKET.to_string(),
            profile: profile.to_string(),
        }
    }

    fn add(&self, service: &SyncService) -> String {
        service
            .add_pair(&self.setup(self.folder.path(), Self::GOOD))
            .unwrap()
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.folder.path().join(name), text).unwrap();
    }

    fn remote_has(&self, name: &str) -> bool {
        let path = RelativePath::parse(name).unwrap();
        self.runtime
            .block_on(self.server.store("").head(&path))
            .unwrap()
            .is_some()
    }

    fn remote_text(&self, name: &str) -> Option<String> {
        let path = RelativePath::parse(name).unwrap();
        self.runtime
            .block_on(self.server.store("").read_text(&path))
            .unwrap()
    }

    fn put_remote_text(&self, name: &str, text: &str) {
        let path = RelativePath::parse(name).unwrap();
        self.runtime
            .block_on(self.server.store("").put_text(&path, text))
            .unwrap();
    }

    fn drive_id(&self) -> String {
        DriveMarker::read(self.folder.path()).unwrap()
    }

    fn put_remote(&self, name: &str, text: &str) {
        let scratch = TempDir::new().unwrap();
        let file = scratch.path().join("upload");
        fs::write(&file, text).unwrap();
        let path = RelativePath::parse(name).unwrap();
        self.runtime
            .block_on(self.server.store("").upload(&path, &file))
            .unwrap();
    }
}

fn wait_for(what: &str, check: impl Fn() -> bool) {
    let started = Instant::now();
    while !check() {
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "timed out waiting for {what}"
        );
        thread::sleep(Duration::from_millis(100));
    }
}

fn status(service: &SyncService, id: &str) -> PairStatus {
    service
        .statuses()
        .into_iter()
        .find(|status| status.id == id)
        .unwrap()
}

fn uploaded(service: &SyncService, id: &str) -> u64 {
    status(service, id)
        .last_summary
        .map(|summary| summary.uploaded)
        .unwrap_or(0)
}

#[test]
fn adding_a_pair_uploads_its_files() {
    let fixture = Fixture::start();
    fixture.write("a.txt", "one");
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the upload", || uploaded(&service, &id) == 1);
    assert!(fixture.remote_has("a.txt"));
    assert_eq!(status(&service, &id).state, PairState::Idle);
}

#[test]
fn a_sync_lists_its_changes_as_recent_activity() {
    let fixture = Fixture::start();
    fixture.write("a.txt", "one");
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the upload", || uploaded(&service, &id) == 1);
    let recent = status(&service, &id).recent;
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].path, "a.txt");
    assert_eq!(recent[0].kind, ChangeKind::Uploaded);
}

#[test]
fn a_local_change_syncs_without_asking() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the first pass", || {
        status(&service, &id).last_summary.is_some()
    });
    fixture.write("later.txt", "new");
    wait_for("the watcher to upload the new file", || {
        fixture.remote_has("later.txt")
    });
}

#[test]
fn sync_now_moves_objects_that_are_not_on_the_drive_away() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the first pass", || {
        status(&service, &id).last_summary.is_some()
    });
    fixture.put_remote("from-phone.txt", "hello");
    service.sync_now(&id).unwrap();
    wait_for("the stray object to move", || {
        !fixture.remote_has("from-phone.txt")
    });
    assert!(!fixture.folder.path().join("from-phone.txt").exists());
}

#[test]
fn a_wrong_secret_is_refused() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let result = service.add_pair(&fixture.setup(fixture.folder.path(), Fixture::WRONG));
    assert!(matches!(result, Err(ServiceError::Connection(_))));
    assert!(service.statuses().is_empty());
}

#[test]
fn a_missing_drive_is_refused() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let missing = fixture.folder.path().join("missing");
    let result = service.add_pair(&fixture.setup(&missing, Fixture::GOOD));
    assert!(matches!(result, Err(ServiceError::MissingDrive(_))));
}

#[test]
fn a_folder_inside_a_synced_folder_is_refused() {
    let fixture = Fixture::start();
    let service = fixture.open();
    fixture.add(&service);
    let inner = fixture.folder.path().join("inner");
    fs::create_dir(&inner).unwrap();
    let result = service.add_pair(&fixture.setup(&inner, Fixture::GOOD));
    assert!(matches!(result, Err(ServiceError::DriveInUse(_))));
}

#[test]
fn pairs_come_back_after_a_restart() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the first pass", || {
        status(&service, &id).last_summary.is_some()
    });
    service.shutdown();
    fixture.write("while-closed.txt", "x");
    let reopened = fixture.open();
    wait_for("the upload after restart", || {
        fixture.remote_has("while-closed.txt")
    });
    assert_eq!(reopened.statuses().len(), 1);
}

#[test]
fn a_paused_pair_does_not_sync_until_resumed() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the first pass", || {
        status(&service, &id).last_summary.is_some()
    });
    service.set_paused(&id, true).unwrap();
    wait_for("the paused state", || {
        status(&service, &id).state == PairState::Paused
    });
    fixture.write("waiting.txt", "x");
    service.sync_now(&id).unwrap();
    thread::sleep(Duration::from_secs(3));
    assert!(!fixture.remote_has("waiting.txt"));
    service.set_paused(&id, false).unwrap();
    wait_for("the upload after resume", || {
        fixture.remote_has("waiting.txt")
    });
}

#[test]
fn removing_a_pair_forgets_it() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    service.remove_pair(&id).unwrap();
    assert!(service.statuses().is_empty());
    assert!(service.settings().is_empty());
}

#[test]
fn many_deletes_wait_for_approval() {
    let fixture = Fixture::start();
    for number in 0..25 {
        fixture.write(&format!("file-{number}.txt"), "x");
    }
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the uploads", || uploaded(&service, &id) == 25);
    for number in 0..25 {
        fs::remove_file(fixture.folder.path().join(format!("file-{number}.txt"))).unwrap();
    }
    service.sync_now(&id).unwrap();
    wait_for("the approval request", || {
        matches!(status(&service, &id).state, PairState::NeedsApproval(_))
    });
    assert!(fixture.remote_has("file-7.txt"));
    service.allow_deletes(&id).unwrap();
    wait_for("the deletes", || !fixture.remote_has("file-7.txt"));
}

#[test]
fn a_pair_whose_profile_is_gone_shows_a_failure() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    service.shutdown();
    fixture.write_credentials(&[]);
    let reopened = fixture.open();
    assert!(matches!(status(&reopened, &id).state, PairState::Failed(_)));
}

#[test]
fn settings_are_saved_as_a_file() {
    let fixture = Fixture::start();
    let service = fixture.open();
    fixture.add(&service);
    let saved = SettingsFile::in_folder(fixture.data.path()).load().unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].bucket, TestServer::BUCKET);
    let text = fs::read_to_string(fixture.data.path().join("pairs.json")).unwrap();
    assert!(!text.contains(TestServer::SECRET));
}

#[test]
fn a_bucket_syncs_with_one_drive_only() {
    let fixture = Fixture::start();
    let service = fixture.open();
    fixture.add(&service);
    let other = TempDir::new().unwrap();
    let result = service.add_pair(&fixture.setup(other.path(), Fixture::GOOD));
    assert!(matches!(result, Err(ServiceError::BucketInUse(_))));
}

#[test]
fn adding_a_drive_marks_it_and_claims_the_bucket() {
    let fixture = Fixture::start();
    let service = fixture.open();
    fixture.add(&service);
    let drive_id = fixture.drive_id();
    assert_eq!(drive_id.len(), 32);
    assert_eq!(
        fixture.remote_text(DriveMarker::FILE_NAME),
        Some(format!("{drive_id}\n"))
    );
}

fn setup_for_bucket(fixture: &Fixture, bucket: &str) -> PairSetup {
    PairSetup {
        bucket: bucket.to_string(),
        region: "eu-west-2".to_string(),
        ..fixture.setup(fixture.folder.path(), Fixture::GOOD)
    }
}

#[test]
fn a_test_says_a_missing_bucket_is_missing_and_does_not_create_it() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let setup = setup_for_bucket(&fixture, "new-backup");
    assert_eq!(
        service.test_connection(&setup).unwrap(),
        BucketState::Missing
    );
    assert_eq!(
        service.test_connection(&setup).unwrap(),
        BucketState::Missing
    );
}

#[test]
fn adding_a_drive_creates_a_missing_bucket_and_claims_it() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let setup = setup_for_bucket(&fixture, "new-backup");
    service.add_pair(&setup).unwrap();
    assert_eq!(service.test_connection(&setup).unwrap(), BucketState::Ready);
    assert_eq!(service.statuses().len(), 1);
}

#[test]
fn a_bucket_with_files_is_refused() {
    let fixture = Fixture::start();
    fixture.put_remote("old.txt", "x");
    let service = fixture.open();
    let result = service.add_pair(&fixture.setup(fixture.folder.path(), Fixture::GOOD));
    assert!(matches!(result, Err(ServiceError::BucketNotEmpty(_))));
    assert!(service.statuses().is_empty());
}

#[test]
fn a_bucket_of_another_drive_is_refused() {
    let fixture = Fixture::start();
    fixture.put_remote_text(DriveMarker::FILE_NAME, "another-drive\n");
    let service = fixture.open();
    let result = service.add_pair(&fixture.setup(fixture.folder.path(), Fixture::GOOD));
    assert!(matches!(result, Err(ServiceError::BucketClaimed(_))));
}

#[test]
fn a_drive_without_its_mark_waits_instead_of_deleting() {
    let fixture = Fixture::start();
    fixture.write("keep.txt", "x");
    let service = fixture.open();
    let id = fixture.add(&service);
    let drive_id = fixture.drive_id();
    wait_for("the upload", || fixture.remote_has("keep.txt"));
    fs::remove_file(fixture.folder.path().join(DriveMarker::FILE_NAME)).unwrap();
    fs::remove_file(fixture.folder.path().join("keep.txt")).unwrap();
    service.sync_now(&id).unwrap();
    wait_for("the missing drive", || {
        status(&service, &id).state == PairState::DriveMissing
    });
    assert!(fixture.remote_has("keep.txt"));
    DriveMarker::new(fixture.folder.path(), &drive_id)
        .write()
        .unwrap();
    fixture.write("back.txt", "x");
    service.sync_now(&id).unwrap();
    wait_for("the upload after the drive came back", || {
        fixture.remote_has("back.txt")
    });
}

#[test]
fn a_renamed_drive_is_found_by_its_mark_and_watched_again() {
    let fixture = Fixture::start();
    let places = TempDir::new().unwrap();
    let first = places.path().join("Photos");
    let second = places.path().join("Photos 1");
    fs::create_dir(&first).unwrap();
    let service = fixture.open();
    let id = service
        .add_pair(&fixture.setup(&first, Fixture::GOOD))
        .unwrap();
    wait_for("the first pass", || {
        status(&service, &id).last_summary.is_some()
    });
    fs::rename(&first, &second).unwrap();
    fs::write(second.join("moved.txt"), "x").unwrap();
    service.sync_now(&id).unwrap();
    wait_for("the upload from the new place", || {
        fixture.remote_has("moved.txt")
    });
    assert!(status(&service, &id).drive.ends_with("Photos 1"));
    assert!(service.settings()[0].drive.ends_with("Photos 1"));
    fs::write(second.join("later.txt"), "x").unwrap();
    wait_for("the watcher at the new place", || {
        fixture.remote_has("later.txt")
    });
}

#[test]
fn a_bucket_taken_by_another_drive_stops_the_sync() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the first pass", || {
        status(&service, &id).last_summary.is_some()
    });
    fixture.put_remote_text(DriveMarker::FILE_NAME, "another-drive\n");
    fixture.write("late.txt", "x");
    service.sync_now(&id).unwrap();
    wait_for("the failure", || {
        matches!(status(&service, &id).state, PairState::Failed(_))
    });
    assert!(!fixture.remote_has("late.txt"));
}

#[test]
fn a_removed_drive_can_pair_with_its_bucket_again() {
    let fixture = Fixture::start();
    fixture.write("a.txt", "one");
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the upload", || fixture.remote_has("a.txt"));
    let drive_id = fixture.drive_id();
    service.remove_pair(&id).unwrap();
    assert_eq!(fixture.drive_id(), drive_id);
    fixture.add(&service);
}

#[test]
fn a_backup_is_restored_to_a_new_drive_that_then_takes_over() {
    let fixture = Fixture::start();
    fixture.write("a.txt", "one");
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the upload", || fixture.remote_has("a.txt"));
    let new_drive = TempDir::new().unwrap();
    service
        .restore_pair(&id, &new_drive.path().display().to_string())
        .unwrap();
    wait_for("the restore", || new_drive.path().join("a.txt").exists());
    wait_for("the new drive to take over", || {
        !new_drive.path().join(RestoreMark::FILE_NAME).exists()
    });
    let new_id = DriveMarker::read(new_drive.path()).unwrap();
    assert_ne!(new_id, fixture.drive_id());
    assert_eq!(
        fixture.remote_text(DriveMarker::FILE_NAME),
        Some(format!("{new_id}\n"))
    );
    fs::write(new_drive.path().join("b.txt"), "two").unwrap();
    fixture.write("old.txt", "from the old drive");
    service.sync_now(&id).unwrap();
    wait_for("the upload from the new drive", || {
        fixture.remote_has("b.txt")
    });
    assert!(!fixture.remote_has("old.txt"));
    assert_eq!(service.settings()[0].drive_id, new_id);
}

#[test]
fn a_drive_with_files_is_refused_for_a_restore() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    let new_drive = TempDir::new().unwrap();
    fs::write(new_drive.path().join("mine.txt"), "x").unwrap();
    let result = service.restore_pair(&id, &new_drive.path().display().to_string());
    assert!(matches!(result, Err(ServiceError::DriveNotEmpty(_))));
}

#[test]
fn system_files_do_not_count_against_an_empty_drive() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let id = fixture.add(&service);
    let new_drive = TempDir::new().unwrap();
    fs::create_dir(new_drive.path().join(".Spotlight-V100")).unwrap();
    fs::write(new_drive.path().join(".DS_Store"), "x").unwrap();
    assert!(
        service
            .restore_pair(&id, &new_drive.path().display().to_string())
            .is_ok()
    );
}

#[test]
fn an_unfinished_restore_can_start_again() {
    let fixture = Fixture::start();
    fixture.write("a.txt", "one");
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the upload", || fixture.remote_has("a.txt"));
    let new_drive = TempDir::new().unwrap();
    RestoreMark::new(new_drive.path(), &id).write().unwrap();
    fs::write(new_drive.path().join("half.txt"), "x").unwrap();
    service
        .restore_pair(&id, &new_drive.path().display().to_string())
        .unwrap();
    wait_for("the restore", || new_drive.path().join("a.txt").exists());
}

#[test]
fn a_file_that_cannot_be_restored_keeps_the_old_drive_and_the_backup() {
    let fixture = Fixture::start();
    fixture.write("a.txt", "one");
    let service = fixture.open();
    let id = fixture.add(&service);
    wait_for("the upload", || fixture.remote_has("a.txt"));
    let new_drive = TempDir::new().unwrap();
    RestoreMark::new(new_drive.path(), &id).write().unwrap();
    fs::create_dir_all(new_drive.path().join("a.txt/in the way")).unwrap();
    service
        .restore_pair(&id, &new_drive.path().display().to_string())
        .unwrap();
    wait_for(
        "the failure",
        || matches!(status(&service, &id).state, PairState::Failed(text) if text.contains("1 files could not be restored")),
    );
    assert_eq!(service.settings()[0].drive_id, fixture.drive_id());
    assert!(RestoreMark::new(new_drive.path(), &id).present());
    assert!(fixture.remote_has("a.txt"));
}

#[test]
fn an_unknown_profile_is_refused() {
    let fixture = Fixture::start();
    let service = fixture.open();
    let result = service.add_pair(&fixture.setup(fixture.folder.path(), "work"));
    assert!(matches!(result, Err(ServiceError::MissingProfile(name)) if name == "work"));
    assert!(service.statuses().is_empty());
}
