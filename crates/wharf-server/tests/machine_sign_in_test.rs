use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_accounts::AddressRange;
use wharf_server::{
    DriveAccess, DriveCatalog, DriveKey, MachineDrives, MachineLogin, NetworkFolders, PeopleSetup,
    ServerConfig, ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use wharf_volumes::Volume;

const PHONE: &str = "100.64.0.9:50000";
const SERVER: &str = "127.0.0.1:50000";
const LISTED: &str = "192.168.1.9:50000";
const USER: &str = "kestrel";
const PASSWORD: &str = "the right word";

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Value,
}

impl Answer {
    fn cookie(&self) -> String {
        let line = self.headers["set-cookie"].to_str().unwrap();
        line.split(';').next().unwrap().to_string()
    }
}

#[derive(Default)]
struct Drives {
    network: Vec<PathBuf>,
    people: Vec<PathBuf>,
}

struct Fixture {
    web: axum::Router,
    shared: TempDir,
    computer: TempDir,
    disk: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        Self::with_login(MachineLogin::fixed(USER, PASSWORD))
    }

    fn with_login(login: MachineLogin) -> Self {
        Self::build(login, None, Drives::default())
    }

    #[cfg(target_os = "macos")]
    fn with_disk(disk: &Path) -> Self {
        Self::with_drives(disk, Drives::default())
    }

    fn with_drives(disk: &Path, drives: Drives) -> Self {
        Self::build(MachineLogin::fixed(USER, PASSWORD), Some(disk), drives)
    }

    fn build(login: MachineLogin, root: Option<&Path>, drives: Drives) -> Self {
        let (shared, computer) = (TempDir::new().unwrap(), TempDir::new().unwrap());
        let root = root.unwrap_or(computer.path()).to_path_buf();
        fs::write(computer.path().join("notes.txt"), "on the computer").unwrap();
        let config = ServerConfig {
            shared_drives: vec![SharedDrive {
                path: shared.path().to_path_buf(),
                access: DriveAccess::ReadWrite,
            }],
            admin_from: vec![AddressRange::parse("192.168.1.9").unwrap()],
            people: PeopleSetup {
                drives: drives.people,
                ..PeopleSetup::default()
            },
            ..ServerConfig::default()
        };
        let disk = Volume {
            name: String::from("Computer"),
            path: root.clone(),
            space: None,
        };
        let network_folders = [std::env::temp_dir()].into_iter().chain(drives.network);
        let catalog = DriveCatalog::new(config, NetworkFolders::fixed(network_folders.collect()))
            .with_machine(MachineDrives::fixed(vec![disk]));
        let network = Volume {
            name: String::from("Photos"),
            path: shared.path().to_path_buf(),
            space: None,
        };
        let state =
            ServerState::new(catalog, VolumeSource::fixed(vec![network])).with_machine_login(login);
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            web: WebApp::shared_router(&options, Arc::new(state)),
            shared,
            computer,
            disk: root,
        }
    }

    async fn send(
        &self,
        peer: &str,
        method: &str,
        path: &str,
        extra: (&str, &str),
        body: Value,
    ) -> Answer {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json")
            .header(extra.0, extra.1)
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = peer.parse().unwrap();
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

    async fn sign_in(&self, name: &str, password: &str) -> Answer {
        let form = json!({ "name": name, "password": password });
        self.send(PHONE, "POST", "/api/session", ("x-test", "1"), form)
            .await
    }

    async fn signed_in(&self) -> String {
        self.sign_in(USER, PASSWORD).await.cookie()
    }

    async fn get(&self, cookie: &str, path: &str) -> Answer {
        self.send(PHONE, "GET", path, ("cookie", cookie), Value::Null)
            .await
    }

    fn computer_address(&self, part: &str) -> String {
        format!("/api/drives/computer-{}/{part}", DriveKey::of(&self.disk))
    }
}

fn names(drives: &Value) -> Vec<&str> {
    let drives = drives.as_array().unwrap().iter();
    drives
        .map(|drive| drive["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn the_login_of_the_computer_makes_an_admin() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let session = fixture.get(&cookie, "/api/session").await;
    assert_eq!(
        session.body,
        json!({ "name": "", "admin": true, "machine": true, "can_sign_in": true, "problem": "" })
    );
}

#[tokio::test]
async fn the_name_may_have_spaces_around_it() {
    let fixture = Fixture::new();
    let answer = fixture.sign_in(" kestrel ", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn the_computer_drives_are_listed_after_the_network_drives() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let drives = fixture.get(&cookie, "/api/drives").await;
    assert_eq!(names(&drives.body), ["Photos", "Computer"]);
    assert_eq!(drives.body[1]["machine"], json!(true));
    assert_eq!(drives.body[1]["writable"], json!(false));
}

#[tokio::test]
async fn a_computer_drive_can_be_browsed() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let folder = fixture
        .get(&cookie, &fixture.computer_address("items?path="))
        .await;
    assert_eq!(folder.body["items"][0]["name"], json!("notes.txt"));
}

#[tokio::test]
async fn a_computer_file_can_be_read() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let text = fixture
        .get(&cookie, &fixture.computer_address("text?path=notes.txt"))
        .await;
    assert_eq!(text.status, StatusCode::OK);
}

#[tokio::test]
async fn a_computer_drive_cannot_be_changed() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let form = json!({ "path": "", "name": "New" });
    let answer = fixture
        .send(
            PHONE,
            "POST",
            &fixture.computer_address("folders"),
            ("cookie", &cookie),
            form,
        )
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert!(!fixture.computer.path().join("New").exists());
}

#[tokio::test]
async fn the_network_drives_stay_writable_after_the_sign_in() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let address = format!(
        "/api/drives/{}/folders",
        DriveKey::of(fixture.shared.path())
    );
    let form = json!({ "path": "", "name": "New" });
    let answer = fixture
        .send(PHONE, "POST", &address, ("cookie", &cookie), form)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn a_wrong_password_is_refused() {
    let fixture = Fixture::new();
    let answer = fixture.sign_in(USER, "a wrong word").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert!(!answer.headers.contains_key("set-cookie"));
}

#[tokio::test]
async fn another_name_is_refused() {
    let fixture = Fixture::new();
    let answer = fixture.sign_in("root", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn many_wrong_passwords_stop_the_sign_in_for_a_while() {
    let fixture = Fixture::new();
    for _ in 0..5 {
        fixture.sign_in(USER, "a wrong word").await;
    }
    let answer = fixture.sign_in(USER, PASSWORD).await;
    assert_eq!(answer.status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn the_sign_in_is_off_in_a_container() {
    let fixture = Fixture::with_login(MachineLogin::off());
    let answer = fixture.sign_in(USER, PASSWORD).await;
    let session = fixture.get("", "/api/session").await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert_eq!(session.body["can_sign_in"], json!(false));
}

#[tokio::test]
async fn signing_out_ends_the_visit() {
    let fixture = Fixture::new();
    let cookie = fixture.signed_in().await;
    let gone = fixture
        .send(
            PHONE,
            "DELETE",
            "/api/session",
            ("cookie", &cookie),
            Value::Null,
        )
        .await;
    let answer = fixture.get(&cookie, "/api/drives").await;
    assert_eq!(gone.cookie(), "wharf_session=");
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn scripts_on_the_page_cannot_read_the_cookie() {
    let fixture = Fixture::new();
    let answer = fixture.sign_in(USER, PASSWORD).await;
    let line = answer.headers["set-cookie"].to_str().unwrap();
    assert!(line.ends_with("Path=/; HttpOnly; SameSite=Lax"));
}

#[tokio::test]
async fn the_cookie_is_only_for_https_when_the_visit_is() {
    let fixture = Fixture::new();
    let form = json!({ "name": USER, "password": PASSWORD });
    let answer = fixture
        .send(
            SERVER,
            "POST",
            "/api/session",
            ("x-forwarded-proto", "https"),
            form,
        )
        .await;
    let line = answer.headers["set-cookie"].to_str().unwrap();
    assert!(line.ends_with("; Secure"));
}

#[tokio::test]
async fn a_listed_admin_does_not_see_the_computer_drives() {
    let fixture = Fixture::new();
    let drives = fixture
        .send(LISTED, "GET", "/api/drives", ("x-test", "1"), Value::Null)
        .await;
    assert_eq!(names(&drives.body), ["Photos"]);
}

#[tokio::test]
async fn a_listed_admin_cannot_open_a_computer_drive() {
    let fixture = Fixture::new();
    let address = fixture.computer_address("items?path=");
    let answer = fixture
        .send(LISTED, "GET", &address, ("x-test", "1"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_made_up_cookie_opens_nothing() {
    let fixture = Fixture::new();
    let answer = fixture.get("wharf_session=abc", "/api/drives").await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_server_itself_is_no_admin_without_the_sign_in() {
    let fixture = Fixture::new();
    let answer = fixture
        .send(SERVER, "GET", "/api/drives", ("x-test", "1"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[cfg(target_os = "macos")]
#[tokio::test]
async fn a_vault_cannot_be_reached_by_another_path_of_the_computer() {
    let fixture = Fixture::with_disk(Path::new("/"));
    let vault = fixture.shared.path().join("Vaults/ada");
    fs::create_dir_all(&vault).unwrap();
    let real = fs::canonicalize(fixture.shared.path()).unwrap();
    let other = format!("System/Volumes/Data{}", real.display());
    let cookie = fixture.signed_in().await;
    let closed = fixture.computer_address(&format!("items?path={other}/Vaults/ada"));
    let shown = fixture.computer_address(&format!("items?path={other}"));
    assert_eq!(
        fixture.get(&cookie, &closed).await.status,
        StatusCode::NOT_FOUND
    );
    let listing = fixture.get(&cookie, &shown).await;
    assert_eq!(listing.status, StatusCode::OK);
    assert_eq!(listing.body["items"], json!([]));
}

async fn assert_the_vault_is_closed(fixture: Fixture) {
    let cookie = fixture.signed_in().await;
    let closed = fixture.computer_address("items?path=away/Vaults/ada");
    assert_eq!(
        fixture.get(&cookie, &closed).await.status,
        StatusCode::NOT_FOUND
    );
    let shown = fixture.computer_address("items?path=away");
    assert_eq!(fixture.get(&cookie, &shown).await.body["items"], json!([]));
}

fn disk_with_a_vault() -> (TempDir, PathBuf) {
    let disk = TempDir::new().unwrap();
    let away = disk.path().join("away");
    fs::create_dir_all(away.join("Vaults/ada")).unwrap();
    (disk, away)
}

#[tokio::test]
async fn a_vault_on_a_network_drive_that_is_not_shared_stays_closed() {
    let (disk, away) = disk_with_a_vault();
    let drives = Drives {
        network: vec![away],
        ..Drives::default()
    };
    assert_the_vault_is_closed(Fixture::with_drives(disk.path(), drives)).await;
}

#[tokio::test]
async fn a_vault_on_a_drive_kept_for_people_stays_closed() {
    let (disk, away) = disk_with_a_vault();
    let drives = Drives {
        people: vec![away],
        ..Drives::default()
    };
    assert_the_vault_is_closed(Fixture::with_drives(disk.path(), drives)).await;
}
