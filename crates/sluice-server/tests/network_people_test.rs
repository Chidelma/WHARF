use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_accounts::{AccountStore, ShareStore};
use sluice_server::{
    AdminNetwork, ConfigFile, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard,
    PeopleSetup, PeopleSource, S3App, ServerConfig, ServerOptions, ServerState, SharedDrive,
    VaultKey, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

const SERVER: &str = "127.0.0.1:50000";
const PROXY: &str = "10.0.0.2:50000";
const PHONE: &str = "100.64.0.9:50000";
const ADMIN: &str = "192.168.1.9:50000";
const HEADER: &str = "tailscale-user-login";
const ADA: &str = "ada@example.com";
const PASSWORD: &str = "correct horse";

struct Fixture {
    web: Router,
    s3: Router,
    state: Arc<ServerState>,
    drive: TempDir,
    _settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::build(true)
    }

    fn build(open: bool) -> Self {
        let drive = TempDir::new().unwrap();
        fs::create_dir(drive.path().join("Vaults")).unwrap();
        let settings = TempDir::new().unwrap();
        let config = ServerConfig {
            shared_drives: vec![SharedDrive {
                path: drive.path().to_path_buf(),
                bucket: String::from("photos"),
                access: DriveAccess::ReadWrite,
            }],
            people: PeopleSetup {
                drives: open
                    .then(|| drive.path().to_path_buf())
                    .into_iter()
                    .collect(),
                ..PeopleSetup::default()
            },
            admin_from: vec![AdminNetwork::parse("192.168.1.9").unwrap()],
            people_from: Some(PeopleSource {
                header: String::from("Tailscale-User-Login"),
                proxies: vec![
                    AdminNetwork::parse("127.0.0.1").unwrap(),
                    AdminNetwork::parse("10.0.0.2").unwrap(),
                ],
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
            web: WebApp::shared_router(&options, Arc::clone(&state)),
            s3: S3App::router(options.s3_listen, &[], Arc::clone(&state)),
            state,
            drive,
            _settings: settings,
        }
    }

    async fn visit(&self, peer: &str, path: &str, names: &[&str]) -> (StatusCode, Value) {
        Self::ask(&self.web, "GET", peer, path, names, Value::Null).await
    }

    async fn session(&self, peer: &str, names: &[&str]) -> Value {
        self.visit(peer, "/api/session", names).await.1
    }

    async fn ask(
        router: &Router,
        method: &str,
        peer: &str,
        path: &str,
        names: &[&str],
        body: Value,
    ) -> (StatusCode, Value) {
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
        let answer = router.clone().oneshot(request).await.unwrap();
        let status = answer.status();
        let bytes = answer.into_body().collect().await.unwrap().to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    fn mine(&self) -> String {
        let key = DriveKey::of(self.drive.path());
        format!("/api/drives/mine-{key}/items?path=")
    }

    fn vault(&self, name: &str) -> PathBuf {
        self.drive.path().join("Vaults").join(name)
    }

    fn people(&self) -> usize {
        self.state.catalog().people().accounts().people().len()
    }

    fn add_with_password(&self, name: &str) {
        let drives = [self.drive.path().to_path_buf()];
        let people = self.state.catalog().people();
        people.join(name, PASSWORD, &drives, &drives).unwrap();
    }
}

#[tokio::test]
async fn the_first_visit_makes_the_vault() {
    let fixture = Fixture::new();
    let session = fixture.session(PROXY, &[ADA]).await;
    assert_eq!(session["name"], ADA);
    assert_eq!(session["network"], true);
    assert_eq!(session["admin"], false);
    assert!(fixture.vault(ADA).is_dir());
}

#[tokio::test]
async fn the_visitor_sees_only_the_vault() {
    let fixture = Fixture::new();
    let (status, drives) = fixture.visit(PROXY, "/api/drives", &[ADA]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(drives.as_array().unwrap().len(), 2);
    assert_eq!(drives[0]["place"], "mine");
    assert_eq!(drives[1]["place"], "shared");
    let (settings, _) = fixture.visit(PROXY, "/api/settings", &[ADA]).await;
    assert_eq!(settings, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_second_device_opens_the_same_vault() {
    let fixture = Fixture::new();
    fixture.visit(PROXY, "/api/drives", &[ADA]).await;
    fs::write(fixture.vault(ADA).join("notes.txt"), "mine").unwrap();
    let path = fixture.mine();
    let (_, folder) = fixture.visit(SERVER, &path, &["ADA@example.com"]).await;
    assert_eq!(folder["items"][0]["name"], "notes.txt");
    assert_eq!(fixture.people(), 1);
}

#[tokio::test]
async fn one_person_cannot_open_the_vault_of_another() {
    let fixture = Fixture::new();
    fixture.visit(PROXY, "/api/drives", &[ADA]).await;
    let path = fixture.mine();
    fs::write(fixture.vault(ADA).join("notes.txt"), "mine").unwrap();
    let (_, folder) = fixture.visit(PROXY, &path, &["bea@example.com"]).await;
    assert_eq!(folder["items"], Value::Array(Vec::new()));
}

#[tokio::test]
async fn many_first_requests_at_once_make_one_person() {
    let fixture = Fixture::new();
    let visits = (0..16).map(|_| fixture.session(PROXY, &[ADA]));
    let sessions = futures_util::future::join_all(visits).await;
    assert!(sessions.iter().all(|session| session["name"] == ADA));
    assert_eq!(fixture.people(), 1);
}

#[tokio::test]
async fn a_name_from_another_address_is_not_believed() {
    let fixture = Fixture::new();
    let (status, _) = fixture.visit(PHONE, "/api/drives", &[ADA]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(fixture.people(), 0);
}

#[tokio::test]
async fn two_names_in_one_request_are_not_believed() {
    let fixture = Fixture::new();
    let names = [ADA, "bea@example.com"];
    let (status, _) = fixture.visit(PROXY, "/api/drives", &names).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn an_empty_name_is_not_believed() {
    let fixture = Fixture::new();
    let (status, _) = fixture.visit(SERVER, "/api/drives", &[" "]).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_proxy_on_the_server_does_not_make_a_person_an_admin() {
    let fixture = Fixture::new();
    assert_eq!(fixture.session(SERVER, &[ADA]).await["admin"], false);
}

#[tokio::test]
async fn the_server_itself_stays_the_admin() {
    let fixture = Fixture::new();
    assert_eq!(fixture.session(SERVER, &[]).await["admin"], true);
}

#[tokio::test]
async fn a_person_from_the_network_can_be_an_admin() {
    let fixture = Fixture::new();
    fixture.session(PROXY, &[ADA]).await;
    let people = fixture.state.catalog().people();
    people.set_admin(&VaultKey::of(ADA), true).unwrap();
    assert_eq!(fixture.session(PROXY, &[ADA]).await["admin"], true);
}

#[tokio::test]
async fn the_s3_port_refuses_a_named_request() {
    let fixture = Fixture::new();
    let (status, _) = Fixture::ask(&fixture.s3, "GET", SERVER, "/", &[ADA], Value::Null).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_name_with_a_password_is_never_taken_over() {
    let fixture = Fixture::new();
    fixture.add_with_password("ada");
    let session = fixture.session(PROXY, &["ada"]).await;
    assert_eq!(session["name"], "");
    assert!(session["problem"].as_str().unwrap().contains("password"));
}

#[tokio::test]
async fn a_removed_person_finds_the_same_files_again() {
    let fixture = Fixture::new();
    fixture.add_with_password("ada");
    fs::write(fixture.vault("ada").join("old.txt"), "old").unwrap();
    let people = fixture.state.catalog().people();
    people.remove(&VaultKey::of("ada")).unwrap();
    assert_eq!(fixture.session(PROXY, &["ada"]).await["name"], "ada");
    assert!(fixture.vault("ada").join("old.txt").is_file());
}

#[tokio::test]
async fn a_name_that_is_a_path_makes_nothing() {
    let fixture = Fixture::new();
    let session = fixture.session(PROXY, &["../ada"]).await;
    assert!(session["problem"].as_str().unwrap().contains("../ada"));
    assert_eq!(
        fs::read_dir(fixture.drive.path().join("Vaults"))
            .unwrap()
            .count(),
        0
    );
}

#[tokio::test]
async fn a_visit_before_the_vaults_are_chosen_says_why() {
    let fixture = Fixture::build(false);
    let session = fixture.session(PROXY, &[ADA]).await;
    assert!(session["problem"].as_str().unwrap().contains("vaults"));
    assert_eq!(fixture.people(), 0);
}

#[tokio::test]
async fn nobody_chooses_a_name_when_the_network_gives_the_names() {
    let fixture = Fixture::new();
    let form = json!({ "name": "ada", "password": PASSWORD });
    let (status, _) = Fixture::ask(&fixture.web, "POST", PHONE, "/api/people", &[], form).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(fixture.session(PHONE, &[]).await["vaults_ready"], false);
}

#[tokio::test]
async fn settings_shows_who_comes_from_the_network() {
    let fixture = Fixture::new();
    fixture.session(PROXY, &[ADA]).await;
    let (_, report) = fixture.visit(ADMIN, "/api/settings", &[]).await;
    assert_eq!(report["people"][0]["network"], true);
}

fn load(people_from: &str) -> Result<ServerConfig, String> {
    let folder = TempDir::new().unwrap();
    let path = folder.path().join("server.json");
    write(&path, people_from);
    ConfigFile::load(&path).map_err(|error| error.to_string())
}

fn write(path: &Path, people_from: &str) {
    fs::write(path, format!(r#"{{"people_from": {people_from}}}"#)).unwrap();
}

#[test]
fn the_settings_file_names_the_header_and_the_proxies() {
    let config = load(r#"{"header": "Remote-User", "proxies": ["127.0.0.1"]}"#).unwrap();
    assert_eq!(config.people_from.unwrap().header, "Remote-User");
}

#[test]
fn a_header_with_a_space_is_refused() {
    let refused = load(r#"{"header": "Remote User", "proxies": ["127.0.0.1"]}"#);
    assert!(refused.unwrap_err().contains("header"));
}

#[test]
fn an_empty_list_of_proxies_is_refused() {
    let refused = load(r#"{"header": "Remote-User", "proxies": []}"#);
    assert!(refused.unwrap_err().contains("proxies"));
}

#[tokio::test]
async fn the_first_visit_makes_the_vaults_folder_of_a_drive_opened_by_hand() {
    let fixture = Fixture::new();
    fs::remove_dir(fixture.drive.path().join("Vaults")).unwrap();
    let (status, _) = fixture.visit(PROXY, "/api/drives", &[ADA]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(fixture.drive.path().join("Vaults").join(ADA).is_dir());
}
