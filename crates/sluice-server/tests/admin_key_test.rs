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
use sluice_accounts::{AccountStore, AddressRange, KeyScope, KeyStore, ShareStore};
use sluice_server::{
    DriveAccess, DriveCatalog, NetworkFolders, PeopleBoard, PeopleSetup, ServerConfig,
    ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

const SERVER: &str = "127.0.0.1:50000";
const FAR: &str = "192.168.1.7:50000";
const ADMIN: &str = "192.168.1.9:50000";
const VPN: &str = "10.8.0.1:50000";
const NETWORK: &str = "/api/settings/network";
const KEYS: &str = "/api/settings/keys";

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
        let catalog = DriveCatalog::new(config, folders)
            .with_file(file)
            .with_people(people);
        let state = ServerState::new(catalog, VolumeSource::fixed(Vec::new()));
        let state = Arc::new(state.with_keys(KeyStore::default()));
        Self {
            web: WebApp::shared_router(&options, Arc::clone(&state)),
            state,
            drive,
            settings,
        }
    }

    fn key(&self, scope: KeyScope) -> String {
        let key = self.state.keys().add("robot", scope, 0).unwrap();
        format!("Bearer {key}")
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
async fn a_key_for_everything_opens_the_settings_from_any_address() {
    let fixture = Fixture::new();
    let key = fixture.key(KeyScope::Everything);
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
async fn a_key_for_apps_opens_only_apps_and_groups() {
    let fixture = Fixture::new();
    let key = fixture.key(KeyScope::Apps);
    assert_eq!(
        fixture.with_key(&key, "/api/settings/apps").await,
        StatusCode::OK
    );
    for path in [
        "/api/settings",
        NETWORK,
        KEYS,
        "/api/drives",
        "/api/mirrors",
    ] {
        assert_eq!(
            fixture.with_key(&key, path).await,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }
}

#[tokio::test]
async fn a_key_for_apps_may_save_a_group() {
    let fixture = Fixture::new();
    let key = fixture.key(KeyScope::Apps);
    let rules = json!({ "rules": [{ "from": "10.42.0.0/16" }] });
    let call = ("POST", "/api/settings/groups/pods");
    let headers = [("authorization", key.as_str())];
    let (status, report) = fixture.ask(call, FAR, &headers, rules).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["groups"][0]["name"], "pods");
}

#[tokio::test]
async fn a_wrong_key_is_refused_even_on_the_server_itself() {
    let fixture = Fixture::new();
    let headers = [("authorization", "Bearer sluice_wrong")];
    let answer = fixture.ask(("GET", "/api/settings"), SERVER, &headers, Value::Null);
    assert_eq!(answer.await.0, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_removed_key_stops_working_at_once() {
    let fixture = Fixture::new();
    let key = fixture.key(KeyScope::Everything);
    let (status, left) = fixture
        .ask(
            ("DELETE", "/api/settings/keys/robot"),
            ADMIN,
            &[],
            Value::Null,
        )
        .await;
    assert_eq!((status, left), (StatusCode::OK, json!([])));
    assert_eq!(
        fixture.with_key(&key, "/api/settings").await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn only_a_person_makes_and_sees_keys() {
    let fixture = Fixture::new();
    let key = fixture.key(KeyScope::Everything);
    assert_eq!(fixture.with_key(&key, KEYS).await, StatusCode::FORBIDDEN);
    let wanted = json!({ "name": "second", "scope": "apps" });
    let headers = [("authorization", key.as_str())];
    let by_key = fixture
        .ask(("POST", KEYS), FAR, &headers, wanted.clone())
        .await;
    assert_eq!(by_key.0, StatusCode::FORBIDDEN);
    let (status, made) = fixture.ask(("POST", KEYS), ADMIN, &[], wanted).await;
    assert_eq!(status, StatusCode::OK);
    assert!(made["key"].as_str().unwrap().starts_with("sluice_"));
    let (_, list) = fixture.ask(("GET", KEYS), ADMIN, &[], Value::Null).await;
    assert_eq!(list.as_array().unwrap().len(), 2);
    assert!(!list.to_string().contains("sluice_"));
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
