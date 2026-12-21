use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_accounts::{AccountStore, AddressRange, ShareStore};
use wharf_server::{
    DriveAccess, DriveCatalog, DriveKey, MachineLogin, NetworkFolders, PeopleBoard, PeopleSetup,
    PeopleSource, ServerConfig, ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use wharf_volumes::Volume;

const PROXY: &str = "10.0.0.2:50000";
const HEADER: &str = "tailscale-user-login";
const ADA: &str = "ada@example.com";
const USER: &str = "kestrel";
const PASSWORD: &str = "the right word";

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

struct Fixture {
    web: axum::Router,
    drive: TempDir,
    _settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let drive = TempDir::new().unwrap();
        fs::create_dir_all(drive.path().join("Vaults").join(ADA)).unwrap();
        fs::write(
            drive.path().join("Vaults").join(ADA).join("mine.txt"),
            "mine",
        )
        .unwrap();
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
            people_from: Some(PeopleSource {
                header: String::from("Tailscale-User-Login"),
                proxies: vec![AddressRange::parse("10.0.0.2").unwrap()],
            }),
            ..ServerConfig::default()
        };
        let accounts = AccountStore::open(settings.path().join("accounts.json")).unwrap();
        let catalog = DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()]))
            .with_people(PeopleBoard::new(accounts, ShareStore::default()));
        let network = Volume {
            name: String::from("Photos"),
            path: drive.path().to_path_buf(),
            space: None,
        };
        let state = ServerState::new(catalog, VolumeSource::fixed(vec![network]))
            .with_machine_login(MachineLogin::fixed(USER, PASSWORD));
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            web: WebApp::shared_router(&options, Arc::new(state)),
            drive,
            _settings: settings,
        }
    }

    async fn send(&self, method: &str, path: &str, cookie: &str, body: Value) -> Answer {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json")
            .header(HEADER, ADA)
            .header("cookie", cookie)
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = PROXY.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = self.web.clone().oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: serde_json::from_slice(&bytes).unwrap_or_default(),
        }
    }

    async fn session(&self, cookie: &str) -> Value {
        self.send("GET", "/api/session", cookie, Value::Null)
            .await
            .body
    }

    async fn admin_view(&self) -> String {
        let form = json!({ "name": USER, "password": PASSWORD });
        let answer = self.send("POST", "/api/session", "", form).await;
        let line = answer.headers["set-cookie"].to_str().unwrap();
        line.split(';').next().unwrap().to_string()
    }

    fn mine(&self) -> String {
        format!(
            "/api/drives/mine-{}/items?path=",
            DriveKey::of(self.drive.path())
        )
    }
}

#[tokio::test]
async fn a_person_can_open_the_admin_view() {
    let fixture = Fixture::new();
    let session = fixture.session("").await;
    assert_eq!(session["admin"], false);
    assert_eq!(session["can_sign_in"], true);
}

#[tokio::test]
async fn the_computer_login_makes_the_person_an_admin() {
    let fixture = Fixture::new();
    let cookie = fixture.admin_view().await;
    let session = fixture.session(&cookie).await;
    assert_eq!(session["admin"], true);
    assert_eq!(session["machine"], true);
}

#[tokio::test]
async fn the_admin_view_keeps_the_name_of_the_person() {
    let fixture = Fixture::new();
    let cookie = fixture.admin_view().await;
    assert_eq!(fixture.session(&cookie).await["name"], ADA);
}

#[tokio::test]
async fn the_admin_view_keeps_my_files() {
    let fixture = Fixture::new();
    let cookie = fixture.admin_view().await;
    let answer = fixture
        .send("GET", &fixture.mine(), &cookie, Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body["items"][0]["name"], "mine.txt");
}

#[tokio::test]
async fn the_admin_view_opens_the_settings() {
    let fixture = Fixture::new();
    let cookie = fixture.admin_view().await;
    let answer = fixture
        .send("GET", "/api/settings", &cookie, Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn a_person_without_the_login_cannot_open_the_settings() {
    let fixture = Fixture::new();
    let answer = fixture.send("GET", "/api/settings", "", Value::Null).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_wrong_password_keeps_the_person_a_person() {
    let fixture = Fixture::new();
    let form = json!({ "name": USER, "password": "wrong" });
    let answer = fixture.send("POST", "/api/session", "", form).await;
    assert_ne!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(fixture.session("").await["admin"], false);
}

#[tokio::test]
async fn leaving_the_admin_view_makes_a_person_again() {
    let fixture = Fixture::new();
    let cookie = fixture.admin_view().await;
    let left = fixture
        .send("DELETE", "/api/session", &cookie, Value::Null)
        .await;
    assert_eq!(left.status, StatusCode::NO_CONTENT);
    let session = fixture.session(&cookie).await;
    assert_eq!(session["admin"], false);
    assert_eq!(session["name"], ADA);
}
