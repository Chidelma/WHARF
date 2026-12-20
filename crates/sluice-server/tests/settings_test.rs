use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_accounts::{AccountStore, ShareStore};
use sluice_server::{
    ConfigFile, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, ServerConfig,
    ServerOptions, ServerState, SharedDrive, VaultKey, VolumeSource, WebApp,
};
use sluice_volumes::Volume;
use tempfile::TempDir;
use tower::ServiceExt;

const SERVER: &str = "127.0.0.1:50000";
const PHONE: &str = "100.64.0.9:50000";
const PASSWORD: &str = "correct horse";

struct Fixture {
    web: axum::Router,
    state: Arc<ServerState>,
    drive: TempDir,
    second: TempDir,
    settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::with_access(DriveAccess::ReadWrite)
    }

    fn with_access(access: DriveAccess) -> Self {
        let (drive, second) = (TempDir::new().unwrap(), TempDir::new().unwrap());
        let settings = TempDir::new().unwrap();
        let config = ServerConfig {
            shared_drives: vec![
                Self::shared(&drive, "photos", access),
                Self::shared(&second, "music", DriveAccess::ReadWrite),
            ],
            ..ServerConfig::default()
        };
        let path = settings.path().join("server.json");
        fs::write(&path, serde_json::to_string(&config).unwrap()).unwrap();
        let accounts = AccountStore::open(settings.path().join("accounts.json")).unwrap();
        let catalog = DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()]))
            .with_file(path.clone())
            .with_people(PeopleBoard::new(
                accounts,
                ShareStore::open(settings.path().join("shares.json")).unwrap(),
            ));
        let volumes = vec![Self::volume(&drive), Self::volume(&second)];
        let state = Arc::new(ServerState::new(catalog, VolumeSource::fixed(volumes)));
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            web: WebApp::shared_router(&options, Arc::clone(&state)),
            state,
            drive,
            second,
            settings,
        }
    }

    fn shared(drive: &TempDir, bucket: &str, access: DriveAccess) -> SharedDrive {
        SharedDrive {
            path: drive.path().to_path_buf(),
            bucket: String::from(bucket),
            access,
        }
    }

    fn volume(drive: &TempDir) -> Volume {
        Volume {
            name: String::from("Drive"),
            path: drive.path().to_path_buf(),
            space: None,
        }
    }

    async fn ask(&self, peer: &str, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = peer.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = self.web.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn admin(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.ask(SERVER, method, path, body).await
    }

    async fn open(&self, drive: &TempDir) -> (StatusCode, Value) {
        self.set_open(drive, true).await
    }

    async fn set_open(&self, drive: &TempDir, open: bool) -> (StatusCode, Value) {
        let path = format!("/api/settings/drives/{}", DriveKey::of(drive.path()));
        self.admin("POST", &path, json!({"open": open})).await
    }

    async fn with_ada() -> Self {
        let fixture = Self::new();
        let (kept, _) = fixture.open(&fixture.drive).await;
        let form = json!({"name": "Ada", "password": PASSWORD});
        let (joined, _) = fixture.ask(PHONE, "POST", "/api/people", form).await;
        assert_eq!((kept, joined), (StatusCode::OK, StatusCode::NO_CONTENT));
        fixture
    }

    async fn sign_in(&self, password: &str) -> StatusCode {
        let form = json!({"name": "Ada", "password": password});
        self.ask(PHONE, "POST", "/api/session", form).await.0
    }

    fn saved(&self) -> ServerConfig {
        ConfigFile::load(&self.settings.path().join("server.json")).unwrap()
    }
}

fn person_address(name: &str, part: &str) -> String {
    format!("/api/settings/people/{}{part}", VaultKey::of(name))
}

#[tokio::test]
async fn a_new_server_has_no_people_and_no_open_drives() {
    let (status, report) = Fixture::new()
        .admin("GET", "/api/settings", Value::Null)
        .await;
    assert_eq!((status, &report["people"]), (StatusCode::OK, &json!([])));
    assert_eq!(report["limits"], json!({}));
    assert_eq!(report["drives"][0]["open"], json!(false));
}

#[tokio::test]
async fn opening_a_drive_makes_the_vaults_folder() {
    let fixture = Fixture::new();
    let (status, report) = fixture.open(&fixture.drive).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["drives"][0]["open"], json!(true));
    assert!(fixture.drive.path().join("Vaults").is_dir());
}

#[tokio::test]
async fn an_open_drive_is_saved() {
    let fixture = Fixture::new();
    fixture.open(&fixture.drive).await;
    assert_eq!(fixture.saved().people.drives, [fixture.drive.path()]);
}

#[tokio::test]
async fn opening_a_read_only_drive_makes_it_writable() {
    let fixture = Fixture::with_access(DriveAccess::ReadOnly);
    fixture.open(&fixture.drive).await;
    assert_eq!(
        fixture.saved().shared_drives[0].access,
        DriveAccess::ReadWrite
    );
}

#[tokio::test]
async fn a_closed_drive_keeps_the_files() {
    let fixture = Fixture::with_ada().await;
    let (_, report) = fixture.set_open(&fixture.drive, false).await;
    assert_eq!(report["drives"][0]["open"], json!(false));
    assert!(fixture.saved().people.drives.is_empty());
    assert!(fixture.drive.path().join("Vaults/Ada").is_dir());
}

#[tokio::test]
async fn a_drive_that_is_not_shared_any_more_is_closed_for_people() {
    let fixture = Fixture::new();
    fixture.open(&fixture.drive).await;
    let path = format!("/api/drives/{}/share", DriveKey::of(fixture.drive.path()));
    fixture.admin("DELETE", &path, Value::Null).await;
    assert!(fixture.saved().people.drives.is_empty());
}

#[tokio::test]
async fn a_drive_that_the_server_does_not_see_cannot_be_opened() {
    let fixture = Fixture::new();
    let body = json!({"open": true});
    let (status, _) = fixture
        .admin("POST", "/api/settings/drives/nothing", body)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_new_person_gets_a_vault_on_every_open_drive() {
    let fixture = Fixture::new();
    fixture.open(&fixture.drive).await;
    fixture.open(&fixture.second).await;
    let form = json!({"name": "Ada", "password": PASSWORD});
    fixture.ask(PHONE, "POST", "/api/people", form).await;
    assert!(fixture.drive.path().join("Vaults/Ada").is_dir());
    assert!(fixture.second.path().join("Vaults/Ada").is_dir());
}

#[tokio::test]
async fn a_name_that_is_used_on_one_drive_makes_no_vault_on_the_others() {
    let fixture = Fixture::new();
    fixture.open(&fixture.drive).await;
    fixture.open(&fixture.second).await;
    fs::create_dir(fixture.second.path().join("Vaults/Ada")).unwrap();
    let form = json!({"name": "Ada", "password": PASSWORD});
    let (status, _) = fixture.ask(PHONE, "POST", "/api/people", form).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(!fixture.drive.path().join("Vaults/Ada").exists());
}

#[tokio::test]
async fn the_limits_are_saved() {
    let fixture = Fixture::new();
    let limits = json!({"file_bytes": 2_000, "person_bytes": 5_000});
    let (_, report) = fixture
        .admin("POST", "/api/settings/limits", limits.clone())
        .await;
    assert_eq!(report["limits"], limits);
    assert_eq!(fixture.saved().people.limits.person_bytes, Some(5_000));
}

#[tokio::test]
async fn limits_can_be_taken_away() {
    let fixture = Fixture::new();
    let path = "/api/settings/limits";
    fixture.admin("POST", path, json!({"file_bytes": 9})).await;
    let none = json!({"file_bytes": null, "person_bytes": null});
    let (_, report) = fixture.admin("POST", path, none).await;
    assert_eq!(report["limits"], json!({}));
}

#[tokio::test]
async fn people_are_listed() {
    let fixture = Fixture::with_ada().await;
    let (_, report) = fixture.admin("GET", "/api/settings", Value::Null).await;
    let ada = json!([{"id": VaultKey::of("Ada"), "name": "Ada", "admin": false, "network": false}]);
    assert_eq!(report["people"], ada);
}

#[tokio::test]
async fn a_person_can_become_an_admin() {
    let fixture = Fixture::with_ada().await;
    let body = json!({"admin": true});
    let (_, report) = fixture
        .admin("POST", &person_address("Ada", "/admin"), body)
        .await;
    assert_eq!(report["people"][0]["admin"], json!(true));
}

#[tokio::test]
async fn a_new_password_replaces_the_old_one() {
    let fixture = Fixture::with_ada().await;
    let body = json!({"password": "battery staple"});
    let (status, _) = fixture
        .admin("POST", &person_address("Ada", "/password"), body)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fixture.sign_in(PASSWORD).await, StatusCode::FORBIDDEN);
    assert_eq!(
        fixture.sign_in("battery staple").await,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn a_removed_person_keeps_their_files_but_cannot_sign_in() {
    let fixture = Fixture::with_ada().await;
    let (_, report) = fixture
        .admin("DELETE", &person_address("Ada", ""), Value::Null)
        .await;
    assert_eq!(report["people"], json!([]));
    assert_eq!(fixture.sign_in(PASSWORD).await, StatusCode::FORBIDDEN);
    assert!(fixture.drive.path().join("Vaults/Ada").is_dir());
}

#[tokio::test]
async fn an_unknown_person_is_not_found() {
    let fixture = Fixture::new();
    let (status, _) = fixture
        .admin("DELETE", &person_address("Nobody", ""), Value::Null)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_stranger_cannot_read_the_settings() {
    let (status, _) = Fixture::new()
        .ask(PHONE, "GET", "/api/settings", Value::Null)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_person_cannot_make_themselves_an_admin() {
    let fixture = Fixture::with_ada().await;
    let people = fixture.state.catalog().people();
    let token = people.accounts().sign_in("Ada", PASSWORD, PHONE).unwrap();
    let mut request = Request::builder()
        .method("POST")
        .uri(person_address("Ada", "/admin"))
        .header("host", "localhost:8080")
        .header("content-type", "application/json")
        .header("cookie", format!("sluice_session={token}"))
        .body(Body::from(json!({"admin": true}).to_string()))
        .unwrap();
    let peer: SocketAddr = PHONE.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let response = fixture.web.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(!people.views()[0].admin);
}
