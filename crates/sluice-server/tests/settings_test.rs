use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_accounts::AccountStore;
use sluice_server::{
    ConfigFile, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeoplePlaces,
    ServerConfig, ServerOptions, ServerState, SharedDrive, VaultKey, VolumeSource, WebApp,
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
                PeoplePlaces::default(),
                NetworkFolders::fixed(vec![std::env::temp_dir()]),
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

    async fn keep_on(&self, drive: &TempDir) -> (StatusCode, Value) {
        let body = json!({"drive": DriveKey::of(drive.path())});
        self.admin("POST", "/api/settings/vaults", body).await
    }

    async fn with_ada() -> Self {
        let fixture = Self::new();
        let (kept, _) = fixture.keep_on(&fixture.drive).await;
        let form = json!({"name": "Ada", "password": PASSWORD});
        let (joined, _) = fixture.ask(PHONE, "POST", "/api/people", form).await;
        assert_eq!((kept, joined), (StatusCode::OK, StatusCode::NO_CONTENT));
        fixture
    }

    async fn sign_in(&self, password: &str) -> StatusCode {
        let form = json!({"name": "Ada", "password": password});
        self.ask(PHONE, "POST", "/api/session", form).await.0
    }

    fn saved(&self) -> Option<PathBuf> {
        let config = ConfigFile::load(&self.settings.path().join("server.json")).unwrap();
        config.vaults_folder
    }
}

fn person_address(name: &str, part: &str) -> String {
    format!("/api/settings/people/{}{part}", VaultKey::of(name))
}

#[tokio::test]
async fn a_new_server_has_no_vaults_and_no_people() {
    let (status, report) = Fixture::new()
        .admin("GET", "/api/settings", Value::Null)
        .await;
    let expected =
        json!({"vaults_folder": "", "shared_folder": "", "vaults_connected": false, "people": []});
    assert_eq!((status, report), (StatusCode::OK, expected));
}

#[tokio::test]
async fn choosing_a_drive_makes_the_vaults_folder() {
    let fixture = Fixture::new();
    let (status, report) = fixture.keep_on(&fixture.drive).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["vaults_connected"], json!(true));
    assert!(fixture.drive.path().join("Vaults").is_dir());
}

#[tokio::test]
async fn the_chosen_drive_is_saved() {
    let fixture = Fixture::new();
    fixture.keep_on(&fixture.drive).await;
    assert_eq!(fixture.saved(), Some(fixture.drive.path().join("Vaults")));
}

#[tokio::test]
async fn a_read_only_drive_cannot_hold_the_vaults() {
    let fixture = Fixture::with_access(DriveAccess::ReadOnly);
    let (status, _) = fixture.keep_on(&fixture.drive).await;
    assert_eq!((status, fixture.saved()), (StatusCode::FORBIDDEN, None));
}

#[tokio::test]
async fn the_vaults_do_not_move_without_the_files() {
    let fixture = Fixture::with_ada().await;
    let (status, answer) = fixture.keep_on(&fixture.second).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("Ada"));
    assert_eq!(fixture.saved(), Some(fixture.drive.path().join("Vaults")));
}

#[tokio::test]
async fn the_vaults_move_after_the_files() {
    let fixture = Fixture::with_ada().await;
    fs::create_dir_all(fixture.second.path().join("Vaults/Ada")).unwrap();
    let (status, _) = fixture.keep_on(&fixture.second).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fixture.saved(), Some(fixture.second.path().join("Vaults")));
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
    assert!(!people.report().people[0].admin);
}

#[tokio::test]
async fn choosing_a_drive_makes_the_shared_folder() {
    let fixture = Fixture::new();
    let (_, report) = fixture.keep_on(&fixture.drive).await;
    let shared = fixture.drive.path().join("Shared");
    assert!(shared.is_dir());
    assert_eq!(report["shared_folder"], json!(shared.display().to_string()));
}

#[tokio::test]
async fn a_shared_folder_of_someone_else_is_never_opened_to_everyone() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.drive.path().join("Shared")).unwrap();
    fs::write(fixture.drive.path().join("Shared/taxes.txt"), "private").unwrap();
    let (status, answer) = fixture.keep_on(&fixture.drive).await;
    assert_eq!((status, fixture.saved()), (StatusCode::BAD_REQUEST, None));
    assert!(answer["message"].as_str().unwrap().contains("Shared"));
}

#[tokio::test]
async fn an_empty_shared_folder_can_be_used() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.drive.path().join("Shared")).unwrap();
    assert_eq!(fixture.keep_on(&fixture.drive).await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_same_drive_can_be_chosen_again() {
    let fixture = Fixture::new();
    fixture.keep_on(&fixture.drive).await;
    fs::remove_file(fixture.drive.path().join("Shared/.sluice-shared")).unwrap();
    fs::write(fixture.drive.path().join("Shared/notes.txt"), "ours").unwrap();
    assert_eq!(fixture.keep_on(&fixture.drive).await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_shared_files_do_not_stay_behind() {
    let fixture = Fixture::new();
    fixture.keep_on(&fixture.drive).await;
    fs::write(fixture.drive.path().join("Shared/notes.txt"), "ours").unwrap();
    let (status, answer) = fixture.keep_on(&fixture.second).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("Copy the whole Shared folder")
    );
}

#[tokio::test]
async fn an_admin_sees_the_shared_files_before_the_drives() {
    let fixture = Fixture::new();
    fixture.keep_on(&fixture.drive).await;
    let (_, drives) = fixture.admin("GET", "/api/drives", Value::Null).await;
    assert_eq!(drives[0]["name"], json!("Shared"));
    assert_eq!(drives[0].get("vault"), None);
}
