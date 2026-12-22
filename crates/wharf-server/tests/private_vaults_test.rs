use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_accounts::{AccountStore, AddressRange, ShareStore};
use wharf_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeopleSetup, PeopleSource,
    ServerConfig, ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};

const PROXY: &str = "10.0.0.2:50000";
const ADMIN: &str = "192.168.1.9:50000";
const HEADER: &str = "tailscale-user-login";
const ADA: &str = "ada@example.com";
const SECRET: &str = "Vaults/ada@example.com/secret.txt";

struct Fixture {
    web: Router,
    drive: TempDir,
    _settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let drive = TempDir::new().unwrap();
        fs::create_dir_all(drive.path().join("Vaults").join(ADA)).unwrap();
        fs::write(drive.path().join(SECRET), "private").unwrap();
        fs::create_dir(drive.path().join("Docs")).unwrap();
        fs::write(drive.path().join("Docs/plan.txt"), "open").unwrap();
        let settings = TempDir::new().unwrap();
        let config = ServerConfig {
            shared_drives: vec![SharedDrive {
                path: drive.path().to_path_buf(),
                access: DriveAccess::ReadWrite,
            }],
            people: PeopleSetup {
                drives: vec![drive.path().to_path_buf()],
                ..PeopleSetup::default()
            },
            admin_from: vec![AddressRange::parse("192.168.1.9").unwrap()],
            people_from: Some(PeopleSource {
                header: String::from("Tailscale-User-Login"),
                proxies: vec![AddressRange::parse("10.0.0.2").unwrap()],
            }),
            ..ServerConfig::default()
        };
        let accounts = AccountStore::open(settings.path().join("accounts.json")).unwrap();
        let catalog = DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()]))
            .with_people(PeopleBoard::new(accounts, ShareStore::default()));
        let state = Arc::new(ServerState::new(catalog, VolumeSource::fixed(Vec::new())));
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            web: WebApp::shared_router(&options, state),
            drive,
            _settings: settings,
        }
    }

    fn id(&self) -> String {
        DriveKey::of(self.drive.path())
    }

    async fn admin_get(&self, path: &str) -> (StatusCode, Vec<u8>) {
        self.send("GET", ADMIN, path, &[], Value::Null).await
    }

    async fn admin_post(&self, path: &str, body: Value) -> (StatusCode, Value) {
        let (status, bytes) = self.send("POST", ADMIN, path, &[], body).await;
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn items(&self, path: &str) -> (StatusCode, Value) {
        let address = format!("/api/drives/{}/items?path={path}", self.id());
        let (status, bytes) = self.admin_get(&address).await;
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn send(
        &self,
        method: &str,
        peer: &str,
        path: &str,
        names: &[&str],
        body: Value,
    ) -> (StatusCode, Vec<u8>) {
        let start = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json");
        let mut request = names
            .iter()
            .fold(start, |request, name| request.header(HEADER, *name))
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = peer.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let answer = self.web.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        (status, bytes.to_vec())
    }

    async fn send_nothing(&self, method: &str, path: &str) -> (StatusCode, Vec<u8>) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .body(Body::empty())
            .unwrap();
        let peer: SocketAddr = ADMIN.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let answer = self.web.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        (status, bytes.to_vec())
    }

    fn names(folder: &Value) -> Vec<String> {
        folder["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_string())
            .collect()
    }

    fn secret_is_kept(&self) -> bool {
        fs::read_to_string(self.drive.path().join(SECRET)).is_ok_and(|text| text == "private")
    }
}

#[tokio::test]
async fn the_admin_does_not_see_the_vaults_folder() {
    let fixture = Fixture::new();
    let (status, folder) = fixture.items("").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(Fixture::names(&folder), vec![String::from("Docs")]);
}

#[tokio::test]
async fn the_admin_cannot_open_the_vaults_folder() {
    let fixture = Fixture::new();
    assert_eq!(fixture.items("Vaults").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_admin_cannot_open_a_vault() {
    let fixture = Fixture::new();
    let (status, _) = fixture.items("Vaults/ada@example.com").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_name_is_matched_without_case() {
    let fixture = Fixture::new();
    assert_eq!(fixture.items("vaults").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_path_through_dots_is_refused() {
    let fixture = Fixture::new();
    let (status, _) = fixture.items("Docs/../Vaults").await;
    assert_ne!(status, StatusCode::OK);
}

#[tokio::test]
async fn the_admin_cannot_read_a_file_in_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/file?path={SECRET}", fixture.id());
    let (status, body) = fixture.admin_get(&address).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!String::from_utf8_lossy(&body).contains("private"));
}

#[tokio::test]
async fn the_admin_cannot_read_the_text_of_a_file_in_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/text?path={SECRET}", fixture.id());
    assert_eq!(fixture.admin_get(&address).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_admin_cannot_rename_the_vaults_folder() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/rename", fixture.id());
    let body = json!({"path": "Vaults", "name": "Open"});
    assert_eq!(
        fixture.admin_post(&address, body).await.0,
        StatusCode::NOT_FOUND
    );
    assert!(fixture.drive.path().join("Vaults").is_dir());
}

#[tokio::test]
async fn the_admin_cannot_delete_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/trash", fixture.id());
    let body = json!({"paths": ["Vaults/ada@example.com"]});
    assert_eq!(
        fixture.admin_post(&address, body).await.0,
        StatusCode::NOT_FOUND
    );
    assert!(fixture.secret_is_kept());
}

#[tokio::test]
async fn the_admin_cannot_make_a_folder_in_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/folders", fixture.id());
    let body = json!({"path": "Vaults/ada@example.com", "name": "planted"});
    assert_eq!(
        fixture.admin_post(&address, body).await.0,
        StatusCode::NOT_FOUND
    );
    assert!(
        !fixture
            .drive
            .path()
            .join("Vaults")
            .join(ADA)
            .join("planted")
            .exists()
    );
}

#[tokio::test]
async fn the_admin_cannot_copy_out_of_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/transfer", fixture.id());
    let body = json!({"action": "copy", "paths": [SECRET], "to": "Docs"});
    assert_eq!(
        fixture.admin_post(&address, body).await.0,
        StatusCode::NOT_FOUND
    );
    assert!(!fixture.drive.path().join("Docs/secret.txt").exists());
}

#[tokio::test]
async fn an_upload_named_vaults_does_not_replace_the_vaults() {
    let fixture = Fixture::new();
    let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    let query = format!("path=&name=Vaults&size=0&sha256={hash}&clash=replace");
    let address = format!("/api/drives/{}/uploads?{query}", fixture.id());
    let (status, _) = fixture.send_nothing("PUT", &address).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(fixture.secret_is_kept());
}

#[tokio::test]
async fn a_moved_item_named_vaults_does_not_replace_the_vaults() {
    let fixture = Fixture::new();
    fs::write(fixture.drive.path().join("Docs/Vaults"), "a file").unwrap();
    let address = format!("/api/drives/{}/transfer", fixture.id());
    let body = json!({"action": "move", "paths": ["Docs/Vaults"], "to": "", "clash": "replace"});
    let (status, _) = fixture.admin_post(&address, body).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(fixture.secret_is_kept());
}

#[tokio::test]
async fn the_admin_cannot_move_into_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/transfer", fixture.id());
    let body =
        json!({"action": "move", "paths": ["Docs/plan.txt"], "to": "Vaults/ada@example.com"});
    assert_eq!(
        fixture.admin_post(&address, body).await.0,
        StatusCode::NOT_FOUND
    );
    assert!(fixture.drive.path().join("Docs/plan.txt").is_file());
}

#[tokio::test]
async fn the_admin_cannot_zip_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/zip?path=Vaults", fixture.id());
    assert_eq!(fixture.admin_get(&address).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_admin_cannot_zip_a_vault_among_other_items() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/zip", fixture.id());
    let mut request = Request::post(address)
        .header("host", "localhost:8080")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("path=&names=Docs%2FVaults"))
        .unwrap();
    let peer: SocketAddr = ADMIN.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let answer = fixture.web.clone().oneshot(request).await.unwrap();
    assert_eq!(answer.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_zip_of_the_whole_drive_leaves_the_vaults_out() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/zip?path=", fixture.id());
    let (status, body) = fixture.admin_get(&address).await;
    let text = String::from_utf8_lossy(&body);
    assert_eq!(status, StatusCode::OK);
    assert!(text.contains("Docs/plan.txt"));
    assert!(!text.contains("Vaults"));
    assert!(!text.contains("private"));
}

#[tokio::test]
async fn a_search_of_the_whole_drive_leaves_the_vaults_out() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/search?query=t&path=", fixture.id());
    let (status, body) = fixture.admin_get(&address).await;
    let text = String::from_utf8_lossy(&body);
    assert_eq!(status, StatusCode::OK);
    assert!(text.contains("plan.txt"));
    assert!(!text.contains("secret.txt"));
    assert!(!text.contains("Vaults"));
}

#[tokio::test]
async fn the_admin_cannot_search_in_a_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/{}/search?query=s&path=Vaults", fixture.id());
    assert_eq!(fixture.admin_get(&address).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_admin_cannot_send_a_vault_to_a_bucket() {
    let fixture = Fixture::new();
    let body = |path: &str| json!({"from": fixture.id(), "paths": [path], "to": "bucket-missing"});
    let (status, refused) = fixture.admin_post("/api/copy", body("Vaults")).await;
    let (_, open) = fixture.admin_post("/api/copy", body("Docs")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_ne!(refused, open);
}

#[tokio::test]
async fn the_admin_cannot_bring_bucket_files_into_the_vaults() {
    let fixture = Fixture::new();
    let body = |folder: &str| json!({"from": "bucket-missing", "paths": ["Vaults"], "to": fixture.id(), "folder": folder});
    let (status, refused) = fixture.admin_post("/api/copy", body("")).await;
    let (_, open) = fixture.admin_post("/api/copy", body("Docs")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_ne!(refused, open);
}

#[tokio::test]
async fn the_person_still_opens_the_vault() {
    let fixture = Fixture::new();
    let address = format!("/api/drives/mine-{}/items?path=", fixture.id());
    let (status, bytes) = fixture
        .send("GET", PROXY, &address, &[ADA], Value::Null)
        .await;
    let folder: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(Fixture::names(&folder), vec![String::from("secret.txt")]);
}
