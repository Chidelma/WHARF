use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_accounts::{AccountStore, AppStore, ShareStore};
use sluice_server::{
    AppBoard, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeopleSetup,
    ServerConfig, ServerOptions, ServerState, SharedDrive, VaultKey, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

const SERVER: &str = "127.0.0.1:50000";
const PHONE: &str = "192.168.1.7:50000";
const APPS: &str = "/api/settings/apps";

struct Fixture {
    web: axum::Router,
    state: Arc<ServerState>,
    drive: TempDir,
}

impl Fixture {
    fn new(access: DriveAccess) -> Self {
        Self::beside(access, &[])
    }

    fn beside(access: DriveAccess, others: &[&TempDir]) -> Self {
        let drive = TempDir::new().unwrap();
        fs::create_dir(drive.path().join("Vaults")).unwrap();
        let path = drive.path().to_path_buf();
        let others = others.iter().map(|other| other.path().to_path_buf());
        let shared = [path.clone()].into_iter().chain(others);
        let config = ServerConfig {
            shared_drives: shared.map(|path| SharedDrive { path, access }).collect(),
            people: PeopleSetup {
                drives: vec![path],
                ..PeopleSetup::default()
            },
            ..ServerConfig::default()
        };
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "0.0.0.0:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        let people = PeopleBoard::new(AccountStore::default(), ShareStore::default());
        let folders = NetworkFolders::fixed(vec![std::env::temp_dir()]);
        let catalog = DriveCatalog::new(config, folders).with_people(people);
        let state = ServerState::new(catalog, VolumeSource::fixed(Vec::new()));
        let apps = AppBoard::new(AppStore::default(), options.s3_listen);
        let state = Arc::new(state.with_apps(apps));
        Self {
            web: WebApp::shared_router(&options, Arc::clone(&state)),
            state,
            drive,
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
        let answer = self.web.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn add(&self, name: &str) -> (StatusCode, Value) {
        let body = json!({ "name": name, "drive": DriveKey::of(self.drive.path()) });
        self.ask(SERVER, "POST", APPS, body).await
    }

    async fn report(&self) -> Value {
        self.ask(SERVER, "GET", APPS, Value::Null).await.1
    }
}

#[tokio::test]
async fn a_new_app_gets_a_folder_and_a_key() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let (status, key) = fixture.add("photos").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(key["access_key"].as_str().unwrap().len(), 20);
    assert_eq!(key["secret_key"].as_str().unwrap().len(), 64);
    assert!(fixture.drive.path().join("Apps/photos").is_dir());
}

#[tokio::test]
async fn the_report_never_shows_a_secret() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let (_, key) = fixture.add("photos").await;
    let report = fixture.report().await;
    assert!(
        !report
            .to_string()
            .contains(key["secret_key"].as_str().unwrap())
    );
    assert_eq!(report["apps"][0]["access_key"], key["access_key"]);
    assert_eq!(report["apps"][0]["connected"], true);
}

#[tokio::test]
async fn the_report_names_the_address_for_apps() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let report = fixture.report().await;
    assert_eq!(report["address"], "http://name-of-this-server:9000");
}

#[tokio::test]
async fn the_report_lists_the_drives_for_new_apps() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let key = DriveKey::of(fixture.drive.path());
    assert_eq!(fixture.report().await["drives"][0]["id"], json!(key));
}

#[tokio::test]
async fn a_drive_that_is_closed_for_people_comes_first() {
    let closed = TempDir::new().unwrap();
    let fixture = Fixture::beside(DriveAccess::ReadWrite, &[&closed]);
    let report = fixture.report().await;
    assert_eq!(
        report["drives"][0]["id"],
        json!(DriveKey::of(closed.path()))
    );
    assert_eq!(report["drives"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn a_read_only_drive_is_not_offered_for_apps() {
    let fixture = Fixture::new(DriveAccess::ReadOnly);
    assert_eq!(fixture.report().await["drives"], json!([]));
}

#[tokio::test]
async fn a_folder_with_files_is_not_given_to_a_new_app() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fs::create_dir_all(fixture.drive.path().join("Apps/photos")).unwrap();
    fs::write(fixture.drive.path().join("Apps/photos/old.txt"), "old").unwrap();
    let (status, answer) = fixture.add("photos").await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(answer["message"].as_str().unwrap().contains("Apps/photos"));
    assert_eq!(fixture.report().await["apps"], json!([]));
}

#[tokio::test]
async fn a_bad_name_is_refused() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    assert_eq!(fixture.add("../Vaults").await.0, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn an_app_cannot_live_on_a_read_only_drive() {
    let fixture = Fixture::new(DriveAccess::ReadOnly);
    assert_eq!(fixture.add("photos").await.0, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_new_key_replaces_the_old_one() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let (_, old) = fixture.add("photos").await;
    let path = format!("{APPS}/photos/key");
    let (status, new) = fixture.ask(SERVER, "POST", &path, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(old["secret_key"], new["secret_key"]);
}

#[tokio::test]
async fn limits_are_set_for_one_app() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let path = format!("{APPS}/photos/limits");
    let limits = json!({ "file_bytes": 10, "space_bytes": 20 });
    let (_, report) = fixture.ask(SERVER, "POST", &path, limits).await;
    assert_eq!(report["apps"][0]["file_bytes"], 10);
    assert_eq!(report["apps"][0]["space_bytes"], 20);
}

#[tokio::test]
async fn a_removed_app_leaves_its_files() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let path = format!("{APPS}/photos");
    let (_, report) = fixture.ask(SERVER, "DELETE", &path, Value::Null).await;
    assert_eq!(report["apps"], json!([]));
    assert!(fixture.drive.path().join("Apps/photos").is_dir());
}

#[tokio::test]
async fn an_unknown_app_is_not_found() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let path = format!("{APPS}/photos/key");
    let (status, _) = fixture.ask(SERVER, "POST", &path, Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn others_cannot_see_the_apps() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let (status, _) = fixture.ask(PHONE, "GET", APPS, Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_app_on_the_server_is_no_admin_once_there_is_one() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    assert_eq!(fixture.report().await["guarded"], false);
    let drives = [fixture.drive.path().to_path_buf()];
    let people = fixture.state.catalog().people();
    people
        .join("Ada", "correct horse", &drives, &drives)
        .unwrap();
    people.set_admin(&VaultKey::of("Ada"), true).unwrap();
    let (status, _) = fixture.ask(SERVER, "GET", APPS, Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_group_is_saved_and_attached() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let rules =
        json!({ "rules": [{ "from": "10.42.0.0/16" }, { "from": "192.168.1.5", "port": 9000 }] });
    let (status, _) = fixture
        .ask(SERVER, "POST", "/api/settings/groups/pods", rules)
        .await;
    assert_eq!(status, StatusCode::OK);
    fixture.add("photos").await;
    let path = format!("{APPS}/photos/groups");
    let chosen = json!({ "groups": ["pods"] });
    let (_, report) = fixture.ask(SERVER, "POST", &path, chosen).await;
    assert_eq!(report["port"], 9000);
    assert_eq!(report["apps"][0]["groups"], json!(["pods"]));
    assert_eq!(report["groups"][0]["apps"], json!(["photos"]));
    assert_eq!(
        report["groups"][0]["rules"][1],
        json!({ "from": "192.168.1.5/32", "port": 9000 })
    );
}

#[tokio::test]
async fn the_port_of_the_app_is_refused_with_the_reason() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let rules = json!({ "rules": [{ "from": "10.42.0.0/16", "port": 3000 }] });
    let path = "/api/settings/groups/pods";
    let (status, answer) = fixture.ask(SERVER, "POST", path, rules).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("9000"));
    assert_eq!(fixture.report().await["groups"], json!([]));
}

#[tokio::test]
async fn a_bad_address_is_refused_with_the_reason() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let rules = json!({ "rules": [{ "from": "my-laptop" }] });
    let path = "/api/settings/groups/pods";
    let (status, answer) = fixture.ask(SERVER, "POST", path, rules).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("my-laptop"));
}

#[tokio::test]
async fn a_group_is_removed() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let path = "/api/settings/groups/pods";
    fixture.ask(SERVER, "POST", path, json!({})).await;
    let (status, report) = fixture.ask(SERVER, "DELETE", path, Value::Null).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["groups"], json!([]));
}

#[tokio::test]
async fn others_cannot_change_a_group() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let path = "/api/settings/groups/pods";
    let (status, _) = fixture.ask(PHONE, "POST", path, json!({})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
