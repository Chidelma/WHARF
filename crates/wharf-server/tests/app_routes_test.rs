use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_accounts::{AccountStore, AddressRange, AppStore, ShareStore};
use wharf_server::{
    AppBoard, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeopleSetup,
    ServerConfig, ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use wharf_volumes::Volume;

const SERVER: &str = "127.0.0.1:50000";
const PHONE: &str = "192.168.1.7:50000";
const APPS: &str = "/api/settings/apps";

struct Fixture {
    web: axum::Router,
    drive: TempDir,
    _settings: TempDir,
}

impl Fixture {
    fn new(access: DriveAccess) -> Self {
        Self::beside(access, &[])
    }

    fn beside(access: DriveAccess, for_people: &[&TempDir]) -> Self {
        let drive = TempDir::new().unwrap();
        let path = drive.path().to_path_buf();
        let open: Vec<PathBuf> = for_people
            .iter()
            .map(|other| other.path().to_path_buf())
            .collect();
        let shared = [path.clone()].into_iter().chain(open.clone());
        let volumes = shared.clone().map(|path| Volume {
            name: String::from("drive"),
            path,
            space: None,
        });
        let config = ServerConfig {
            shared_drives: shared.map(|path| SharedDrive { path, access }).collect(),
            people: PeopleSetup {
                drives: open,
                ..PeopleSetup::default()
            },
            admin_from: vec![AddressRange::parse("127.0.0.1").unwrap()],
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
        let settings = TempDir::new().unwrap();
        let file = settings.path().join("server.json");
        fs::write(&file, serde_json::to_string(&config).unwrap()).unwrap();
        let catalog = DriveCatalog::new(config, folders)
            .with_file(file)
            .with_people(people);
        let state = ServerState::new(catalog, VolumeSource::fixed(volumes.collect()));
        let apps = AppBoard::new(AppStore::default(), options.s3_listen);
        let state = Arc::new(state.with_apps(apps));
        Self {
            web: WebApp::shared_router(&options, state),
            drive,
            _settings: settings,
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
async fn a_drive_open_for_people_is_not_offered_for_apps() {
    let open = TempDir::new().unwrap();
    let fixture = Fixture::beside(DriveAccess::ReadWrite, &[&open]);
    let report = fixture.report().await;
    assert_eq!(
        report["drives"],
        json!([{ "id": DriveKey::of(fixture.drive.path()), "name": report["drives"][0]["name"] }])
    );
}

#[tokio::test]
async fn an_app_cannot_use_a_drive_open_for_people() {
    let open = TempDir::new().unwrap();
    let fixture = Fixture::beside(DriveAccess::ReadWrite, &[&open]);
    let body = json!({ "name": "photos", "drive": DriveKey::of(open.path()) });
    let (status, answer) = fixture.ask(SERVER, "POST", APPS, body).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("for people or for apps, not both")
    );
    assert!(!open.path().join("Apps").exists());
}

#[tokio::test]
async fn a_drive_with_an_app_cannot_be_opened_for_people() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let path = format!(
        "/api/settings/drives/{}",
        DriveKey::of(fixture.drive.path())
    );
    let (status, answer) = fixture
        .ask(SERVER, "POST", &path, json!({ "open": true }))
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        answer["message"]
            .as_str()
            .unwrap()
            .contains("security group photos")
    );
    assert!(!fixture.drive.path().join("Vaults").exists());
}

#[tokio::test]
async fn the_people_report_names_the_group_on_a_drive() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let (_, report) = fixture
        .ask(SERVER, "GET", "/api/settings", Value::Null)
        .await;
    assert_eq!(report["drives"][0]["group"], "photos");
    assert_eq!(report["drives"][0]["open"], false);
}

#[tokio::test]
async fn a_drive_without_an_app_can_be_opened_for_people() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let path = format!(
        "/api/settings/drives/{}",
        DriveKey::of(fixture.drive.path())
    );
    let (status, report) = fixture
        .ask(SERVER, "POST", &path, json!({ "open": true }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["drives"][0]["group"], "");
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
async fn a_group_is_made_with_its_addresses() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let body = json!({
        "name": "photos",
        "drive": DriveKey::of(fixture.drive.path()),
        "allow": ["10.42.0.0/16", "192.168.1.5"]
    });
    let (status, _) = fixture.ask(SERVER, "POST", APPS, body).await;
    assert_eq!(status, StatusCode::OK);
    let report = fixture.report().await;
    assert_eq!(report["port"], 9000);
    assert_eq!(
        report["apps"][0]["allow"],
        json!(["10.42.0.0/16", "192.168.1.5/32"])
    );
}

#[tokio::test]
async fn new_addresses_replace_the_old_ones() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let path = format!("{APPS}/photos/allow");
    let allow = json!({ "allow": ["192.168.1.0/24"] });
    let (status, report) = fixture.ask(SERVER, "POST", &path, allow).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["apps"][0]["allow"], json!(["192.168.1.0/24"]));
}

#[tokio::test]
async fn a_bad_address_is_refused_with_the_reason() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let path = format!("{APPS}/photos/allow");
    let allow = json!({ "allow": ["my-laptop"] });
    let (status, answer) = fixture.ask(SERVER, "POST", &path, allow).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(answer["message"].as_str().unwrap().contains("my-laptop"));
    assert_eq!(fixture.report().await["apps"][0]["allow"], json!([]));
}

#[tokio::test]
async fn a_bad_address_makes_no_group() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    let body =
        json!({ "name": "photos", "drive": DriveKey::of(fixture.drive.path()), "allow": ["nope"] });
    let (status, _) = fixture.ask(SERVER, "POST", APPS, body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(fixture.report().await["apps"], json!([]));
}

#[tokio::test]
async fn others_cannot_change_the_addresses() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("photos").await;
    let path = format!("{APPS}/photos/allow");
    let (status, _) = fixture
        .ask(PHONE, "POST", &path, json!({ "allow": [] }))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_limited_key_is_made_for_a_folder() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("tachyon").await;
    let path = format!("{APPS}/tachyon/keys");
    let body = json!({ "name": "tachyon-staging", "prefix": "staging/" });
    let (status, key) = fixture.ask(SERVER, "POST", &path, body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(key["name"], "tachyon");
    assert_eq!(key["key_name"], "tachyon-staging");
    assert_eq!(key["prefix"], "staging/");
    assert_eq!(key["secret_key"].as_str().unwrap().len(), 64);
    assert!(key.get("read_only").is_none());
}

#[tokio::test]
async fn the_report_lists_limited_keys_without_secrets() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("terrakube").await;
    let path = format!("{APPS}/terrakube/keys");
    let body = json!({ "name": "backup", "prefix": "tfstate/one/", "read_only": true });
    let (_, key) = fixture.ask(SERVER, "POST", &path, body).await;
    let report = fixture.report().await;
    let shown = &report["apps"][0]["keys"][0];
    assert_eq!(shown["name"], "backup");
    assert_eq!(shown["prefix"], "tfstate/one/");
    assert_eq!(shown["read_only"], true);
    assert_eq!(shown["access_key"], key["access_key"]);
    assert!(
        !report
            .to_string()
            .contains(key["secret_key"].as_str().unwrap())
    );
}

#[tokio::test]
async fn a_limited_key_with_a_bad_folder_is_refused() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("terrakube").await;
    let path = format!("{APPS}/terrakube/keys");
    let body = json!({ "name": "backup", "prefix": "../other/" });
    let (status, _) = fixture.ask(SERVER, "POST", &path, body).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_limited_key_is_removed() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("terrakube").await;
    let path = format!("{APPS}/terrakube/keys");
    fixture
        .ask(SERVER, "POST", &path, json!({ "name": "backup" }))
        .await;
    let (status, report) = fixture
        .ask(SERVER, "DELETE", &format!("{path}/backup"), Value::Null)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(report["apps"][0].get("keys").is_none());
}

#[tokio::test]
async fn removing_a_missing_key_is_not_found() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("terrakube").await;
    let path = format!("{APPS}/terrakube/keys/backup");
    let (status, _) = fixture.ask(SERVER, "DELETE", &path, Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn others_cannot_make_limited_keys() {
    let fixture = Fixture::new(DriveAccess::ReadWrite);
    fixture.add("terrakube").await;
    let path = format!("{APPS}/terrakube/keys");
    let (status, _) = fixture
        .ask(PHONE, "POST", &path, json!({ "name": "backup" }))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
