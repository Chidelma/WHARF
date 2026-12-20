use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_s3::AwsFiles;
use sluice_server::{
    BucketBoard, ConfigFile, DriveAccess, DriveCatalog, DriveKey, MirrorHost, NetworkFolders,
    ServerConfig, ServerOptions, ServerState, VolumeSource, WebApp,
};
use sluice_test_server::TestServer;
use sluice_volumes::Volume;
use tempfile::TempDir;
use tower::ServiceExt;

const LOCAL: &str = "127.0.0.1:50000";
const OTHER: &str = "192.168.1.5:50000";
const LISTED: &str = "192.168.1.9:50000";
const SETTINGS: &str =
    r#"{"shared_drives":[],"hosts":["files.home"],"admin_from":["192.168.1.9"]}"#;

struct Fixture {
    router: axum::Router,
    drive: TempDir,
    settings: TempDir,
    _aws: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::with_settings(SETTINGS)
    }

    fn with_settings(text: &str) -> Self {
        let settings = TempDir::new().unwrap();
        let path = settings.path().join("server.json");
        fs::write(&path, text).unwrap();
        let catalog = DriveCatalog::new(
            ConfigFile::load(&path).unwrap(),
            NetworkFolders::fixed(vec![std::env::temp_dir()]),
        )
        .with_file(path);
        Self::build(settings, catalog)
    }

    fn without_file() -> Self {
        let catalog = DriveCatalog::new(
            ServerConfig::default(),
            NetworkFolders::fixed(vec![std::env::temp_dir()]),
        );
        Self::build(TempDir::new().unwrap(), catalog)
    }

    fn build(settings: TempDir, catalog: DriveCatalog) -> Self {
        let drive = TempDir::new().unwrap();
        fs::write(drive.path().join("notes.txt"), "hello").unwrap();
        let aws = TempDir::new().unwrap();
        TestServer::write_profiles(aws.path(), &[("default", TestServer::SECRET)]);
        let path = settings.path().join("server.json");
        let files = AwsFiles::in_folder(aws.path());
        let board = BucketBoard::new(Some(path.clone()), Vec::new(), files.clone());
        let volume = Volume {
            name: String::from("My Photos"),
            path: drive.path().to_path_buf(),
            space: None,
        };
        let state = ServerState::new(catalog, VolumeSource::fixed(vec![volume]))
            .with_buckets(board)
            .with_mirrors(MirrorHost::open(&path, files).unwrap());
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            router: WebApp::router(&options, state),
            drive,
            settings,
            _aws: aws,
        }
    }

    fn saved(&self) -> ServerConfig {
        ConfigFile::load(&self.config_path()).unwrap()
    }

    fn config_path(&self) -> PathBuf {
        self.settings.path().join("server.json")
    }

    fn address(&self, part: &str) -> String {
        format!("/api/drives/{}/{part}", DriveKey::of(self.drive.path()))
    }

    async fn send_from(
        &self,
        peer: &str,
        method: &str,
        address: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(address)
            .header("host", "localhost:8080")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = peer.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn share_from(&self, peer: &str, access: &str) -> (StatusCode, Value) {
        self.send_from(
            peer,
            "POST",
            &self.address("share"),
            json!({ "access": access }),
        )
        .await
    }

    async fn share(&self, access: &str) -> StatusCode {
        self.share_from(LOCAL, access).await.0
    }

    async fn stop(&self) -> (StatusCode, Value) {
        self.send_from(LOCAL, "DELETE", &self.address("share"), json!({}))
            .await
    }

    async fn items(&self) -> StatusCode {
        self.send_from(LOCAL, "GET", &self.address("items?path="), json!({}))
            .await
            .0
    }

    async fn new_folder(&self) -> StatusCode {
        let body = json!({ "path": "", "name": "New" });
        self.send_from(LOCAL, "POST", &self.address("folders"), body)
            .await
            .0
    }

    async fn first_drive(&self) -> Value {
        self.send_from(LOCAL, "GET", "/api/drives", json!({}))
            .await
            .1[0]
            .clone()
    }
}

#[tokio::test]
async fn a_drive_that_is_not_shared_does_not_open() {
    assert_eq!(Fixture::new().items().await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn sharing_answers_without_content() {
    assert_eq!(
        Fixture::new().share("read-only").await,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn a_shared_drive_opens_at_once() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    assert_eq!(fixture.items().await, StatusCode::OK);
}

#[tokio::test]
async fn a_drive_shared_for_reading_refuses_changes() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    assert_eq!(fixture.new_folder().await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_drive_shared_for_writing_takes_changes() {
    let fixture = Fixture::new();
    fixture.share("read-write").await;
    assert!(fixture.new_folder().await.is_success());
}

#[tokio::test]
async fn the_drive_list_marks_the_shared_drive() {
    let fixture = Fixture::new();
    fixture.share("read-write").await;
    let drive = fixture.first_drive().await;
    assert_eq!(
        (&drive["shared"], &drive["writable"]),
        (&json!(true), &json!(true))
    );
}

#[tokio::test]
async fn the_shared_drive_is_saved() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    let drive = fixture.saved().shared_drives[0].clone();
    assert_eq!(
        (drive.path, drive.bucket, drive.access),
        (
            fixture.drive.path().to_path_buf(),
            String::from("my-photos"),
            DriveAccess::ReadOnly
        )
    );
}

#[tokio::test]
async fn other_settings_are_kept() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    assert_eq!(fixture.saved().hosts, vec![String::from("files.home")]);
}

#[tokio::test]
async fn drives_added_to_the_file_by_hand_are_kept() {
    let fixture = Fixture::new();
    let text =
        r#"{"shared_drives":[{"path":"/Volumes/Other","bucket":"other","access":"read-only"}]}"#;
    fs::write(fixture.config_path(), text).unwrap();
    fixture.share("read-only").await;
    assert_eq!(fixture.saved().shared_drives.len(), 2);
}

#[tokio::test]
async fn sharing_again_changes_the_access_and_keeps_one_entry() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    fixture.share("read-write").await;
    let accesses: Vec<DriveAccess> = fixture
        .saved()
        .shared_drives
        .iter()
        .map(|drive| drive.access)
        .collect();
    assert_eq!(accesses, vec![DriveAccess::ReadWrite]);
}

#[tokio::test]
async fn sharing_again_keeps_the_bucket_name() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    fixture.share("read-write").await;
    assert_eq!(fixture.saved().shared_drives[0].bucket, "my-photos");
}

#[tokio::test]
async fn another_computer_cannot_share() {
    assert_eq!(
        Fixture::new().share_from(OTHER, "read-only").await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn a_refused_request_shares_nothing() {
    let fixture = Fixture::new();
    fixture.share_from(OTHER, "read-only").await;
    assert_eq!(fixture.items().await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_listed_address_can_share() {
    assert_eq!(
        Fixture::new().share_from(LISTED, "read-only").await.0,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn another_computer_cannot_stop_sharing() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    let answer = fixture
        .send_from(OTHER, "DELETE", &fixture.address("share"), json!({}))
        .await;
    assert_eq!(answer.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_unknown_drive_cannot_be_shared() {
    let body = json!({ "access": "read-only" });
    let answer = Fixture::new()
        .send_from(LOCAL, "POST", "/api/drives/0123456789abcdef/share", body)
        .await;
    assert_eq!(
        answer,
        (
            StatusCode::NOT_FOUND,
            json!({ "message": "this is not a network drive that is connected to the server now" })
        )
    );
}

#[tokio::test]
async fn an_unknown_access_is_refused() {
    assert!(Fixture::new().share("everything").await.is_client_error());
}

#[tokio::test]
async fn a_stopped_drive_does_not_open() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    fixture.stop().await;
    assert_eq!(fixture.items().await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_stopped_drive_leaves_the_settings_file() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    fixture.stop().await;
    assert!(fixture.saved().shared_drives.is_empty());
}

#[tokio::test]
async fn a_drive_that_is_not_shared_cannot_be_stopped() {
    assert_eq!(Fixture::new().stop().await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_server_without_a_settings_file_says_so() {
    let answer = Fixture::without_file().share_from(LOCAL, "read-only").await;
    assert_eq!(
        answer.1["message"],
        "This server has no settings file to save shared drives in."
    );
}

#[tokio::test]
async fn a_failed_save_shares_nothing() {
    let fixture = Fixture::new();
    fs::write(fixture.config_path(), "{").unwrap();
    fixture.share("read-only").await;
    assert_eq!(fixture.items().await, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_mirrored_drive_stays_shared() {
    let fixture = Fixture::new();
    fixture.share("read-only").await;
    let server = TestServer::start().await;
    let form = json!({
        "name": "Backup",
        "endpoint": server.endpoint,
        "bucket": TestServer::BUCKET,
    });
    let bucket = fixture.send_from(LOCAL, "POST", "/api/buckets", form).await;
    let mirror = json!({
        "drive": DriveKey::of(fixture.drive.path()),
        "bucket": bucket.1["id"],
    });
    let started = fixture
        .send_from(LOCAL, "POST", "/api/mirrors", mirror)
        .await;
    assert_eq!(
        (started.0, fixture.stop().await.0),
        (StatusCode::CREATED, StatusCode::CONFLICT)
    );
}
