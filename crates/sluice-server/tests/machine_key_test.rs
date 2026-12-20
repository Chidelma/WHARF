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
use sluice_accounts::{AccountStore, AddressRange, ShareStore};
use sluice_server::{
    DriveAccess, DriveCatalog, MachineKey, NetworkFolders, PeopleBoard, PeopleSetup, ServerConfig,
    ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

const SERVER: &str = "127.0.0.1:50000";
const FAR: &str = "192.168.1.7:50000";
const ADMIN: &str = "192.168.1.9:50000";
const VPN: &str = "10.8.0.1:50000";
const NETWORK: &str = "/api/settings/network";

struct Fixture {
    web: Router,
    state: Arc<ServerState>,
    drive: TempDir,
    settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        let drive = TempDir::new().unwrap();
        let settings = TempDir::new().unwrap();
        let file = settings.path().join("server.json");
        fs::create_dir(drive.path().join("Vaults")).unwrap();
        fs::write(&file, "{}").unwrap();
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
            ..ServerConfig::default()
        };
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        let people = PeopleBoard::new(AccountStore::default(), ShareStore::default());
        let folders = NetworkFolders::fixed(vec![std::env::temp_dir()]);
        let machine_key = MachineKey::open(&file).unwrap();
        let catalog = DriveCatalog::new(config, folders)
            .with_file(file)
            .with_people(people);
        let state = ServerState::new(catalog, VolumeSource::fixed(Vec::new()));
        let state = Arc::new(state.with_machine_key(machine_key));
        Self {
            web: WebApp::shared_router(&options, Arc::clone(&state)),
            state,
            drive,
            settings,
        }
    }

    fn key(&self) -> String {
        let path = self.settings.path().join(MachineKey::FILE);
        format!("Bearer {}", fs::read_to_string(path).unwrap().trim())
    }

    async fn ask(
        &self,
        (method, path): (&str, &str),
        peer: &str,
        headers: &[(&str, &str)],
        body: Value,
    ) -> (StatusCode, Value) {
        let start = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json");
        let mut request = headers
            .iter()
            .fold(start, |request, (name, value)| {
                request.header(*name, *value)
            })
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = peer.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let answer = self.web.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn with_key(&self, key: &str, path: &str) -> StatusCode {
        let headers = [("authorization", key)];
        self.ask(("GET", path), FAR, &headers, Value::Null).await.0
    }
}

#[tokio::test]
async fn the_key_of_the_machine_opens_the_settings_from_any_address() {
    let fixture = Fixture::new();
    let key = fixture.key();
    assert_eq!(
        fixture.with_key(&key, "/api/settings").await,
        StatusCode::OK
    );
    assert_eq!(fixture.with_key(&key, NETWORK).await, StatusCode::OK);
    assert_eq!(
        fixture.with_key(&key, "/api/settings/apps").await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn the_key_still_works_when_there_is_an_admin_account() {
    let fixture = Fixture::new();
    let drives = [fixture.drive.path().to_path_buf()];
    let people = fixture.state.catalog().people();
    people
        .join("Ada", "correct horse", &drives, &drives)
        .unwrap();
    people
        .set_admin(&sluice_server::VaultKey::of("Ada"), true)
        .unwrap();
    assert_eq!(
        fixture.with_key(&fixture.key(), "/api/settings").await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_wrong_key_is_refused_even_on_the_server_itself() {
    let fixture = Fixture::new();
    let headers = [("authorization", "Bearer sluice_wrong")];
    let (status, _) = fixture
        .ask(("GET", "/api/settings"), SERVER, &headers, Value::Null)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_key_stays_the_same_after_a_restart() {
    let fixture = Fixture::new();
    let again = MachineKey::open(&fixture.settings.path().join("server.json")).unwrap();
    assert!(again.matches(fixture.key().trim_start_matches("Bearer ")));
}

#[tokio::test]
async fn a_file_that_holds_no_key_stops_the_start() {
    let settings = TempDir::new().unwrap();
    fs::write(settings.path().join(MachineKey::FILE), "hello").unwrap();
    assert!(MachineKey::open(&settings.path().join("server.json")).is_err());
}

#[cfg(unix)]
#[tokio::test]
async fn only_the_owner_can_read_the_key() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let path = fixture.settings.path().join(MachineKey::FILE);
    let mode = fs::metadata(path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[tokio::test]
async fn the_header_that_names_people_is_set_while_the_server_runs() {
    let fixture = Fixture::new();
    let person = [("x-vpn-user", "ada@example.com")];
    let before = fixture
        .ask(("GET", "/api/drives"), VPN, &person, Value::Null)
        .await;
    assert_eq!(before.0, StatusCode::UNAUTHORIZED);
    let source = json!({ "header": "X-VPN-User", "proxies": ["10.8.0.1"] });
    let (status, view) = fixture.ask(("POST", NETWORK), ADMIN, &[], source).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(view["last_visit"]["address"], "10.8.0.1");
    assert_eq!(view["last_visit"]["headers"][0]["value"], "ada@example.com");
    let after = fixture
        .ask(("GET", "/api/drives"), VPN, &person, Value::Null)
        .await;
    assert_eq!(after.0, StatusCode::OK);
    let made = fs::read_dir(fixture.drive.path().join("Vaults")).unwrap();
    assert_eq!(made.count(), 1);
    let file = fs::read_to_string(fixture.settings.path().join("server.json")).unwrap();
    assert!(file.contains("X-VPN-User"));
    let (_, view) = fixture
        .ask(("DELETE", NETWORK), ADMIN, &[], Value::Null)
        .await;
    assert!(view["people_from"].is_null());
}

#[tokio::test]
async fn a_header_that_every_browser_sends_cannot_name_people() {
    let fixture = Fixture::new();
    for header in ["User-Agent", "Cookie", "X-Forwarded-For", "Sec-Fetch-Site"] {
        let source = json!({ "header": header, "proxies": ["10.8.0.1"] });
        let (status, _) = fixture.ask(("POST", NETWORK), ADMIN, &[], source).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{header}");
    }
}

#[tokio::test]
async fn the_last_visit_hides_secrets_and_skips_plain_visits() {
    let fixture = Fixture::new();
    let headers = [("x-access-token", "abc"), ("x-vpn-user", "ada")];
    fixture
        .ask(("GET", "/api/session"), VPN, &headers, Value::Null)
        .await;
    let (_, view) = fixture.ask(("GET", NETWORK), ADMIN, &[], Value::Null).await;
    let seen = view["last_visit"]["headers"].to_string();
    assert!(seen.contains("ada") && !seen.contains("abc"), "{seen}");
    assert_eq!(view["last_visit"]["address"], "10.8.0.1");
}
