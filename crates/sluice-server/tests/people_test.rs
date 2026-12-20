use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_accounts::AccountStore;
use sluice_server::{
    AdminNetwork, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, PeopleBoard, PeoplePlaces,
    S3App, ServerConfig, ServerOptions, ServerState, SharedDrive, VaultKey, VolumeSource, WebApp,
};
use sluice_volumes::Volume;
use tempfile::TempDir;
use tower::ServiceExt;

const SERVER: &str = "127.0.0.1:50000";
const PHONE: &str = "100.64.0.9:50000";
const LAPTOP: &str = "192.168.1.5:50000";
const LISTED: &str = "192.168.1.9:50000";
const PASSWORD: &str = "correct horse";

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

    fn place(&self) -> &str {
        self.headers["location"].to_str().unwrap()
    }

    fn message(&self) -> &str {
        self.body["message"].as_str().unwrap()
    }
}

struct Call<'a> {
    peer: &'a str,
    method: &'a str,
    path: &'a str,
    headers: Vec<(&'a str, &'a str)>,
    body: Value,
}

impl<'a> Call<'a> {
    fn new(peer: &'a str, method: &'a str, path: &'a str) -> Self {
        Self {
            peer,
            method,
            path,
            headers: Vec::new(),
            body: Value::Null,
        }
    }

    fn header(mut self, name: &'a str, value: &'a str) -> Self {
        self.headers.push((name, value));
        self
    }

    fn body(self, body: Value) -> Self {
        Self { body, ..self }
    }

    fn request(&self) -> Request<Body> {
        let start = Request::builder()
            .method(self.method)
            .uri(self.path)
            .header("host", "localhost:8080")
            .header("content-type", "application/json");
        let mut request = self
            .headers
            .iter()
            .fold(start, |request, (name, value)| {
                request.header(*name, *value)
            })
            .body(Body::from(self.body.to_string()))
            .unwrap();
        let peer: SocketAddr = self.peer.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        request
    }
}

struct Fixture {
    web: axum::Router,
    s3: axum::Router,
    state: Arc<ServerState>,
    drive: TempDir,
    settings: TempDir,
}

impl Fixture {
    fn new() -> Self {
        Self::build(true)
    }

    fn without_vaults() -> Self {
        Self::build(false)
    }

    fn build(vaults: bool) -> Self {
        let drive = TempDir::new().unwrap();
        let settings = TempDir::new().unwrap();
        fs::write(drive.path().join("secret.txt"), "for the admin").unwrap();
        fs::create_dir(drive.path().join("Vaults")).unwrap();
        fs::create_dir(drive.path().join("Shared")).unwrap();
        let config = ServerConfig {
            shared_drives: vec![SharedDrive {
                path: drive.path().to_path_buf(),
                bucket: String::from("photos"),
                access: DriveAccess::ReadWrite,
            }],
            admin_from: vec![AdminNetwork::parse("192.168.1.9").unwrap()],
            ..ServerConfig::default()
        };
        let accounts = AccountStore::open(settings.path().join("accounts.json")).unwrap();
        let folder = vaults.then(|| drive.path().join("Vaults"));
        let catalog = DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()]))
            .with_people(PeopleBoard::new(
                accounts,
                PeoplePlaces {
                    vaults: folder,
                    shared: Some(drive.path().join("Shared")),
                },
                NetworkFolders::fixed(vec![std::env::temp_dir()]),
            ));
        let volume = Volume {
            name: String::from("Photos"),
            path: drive.path().to_path_buf(),
            space: None,
        };
        let state = Arc::new(ServerState::new(catalog, VolumeSource::fixed(vec![volume])));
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
            settings,
        }
    }

    async fn send(&self, call: Call<'_>) -> Answer {
        Self::ask(&self.web, call).await
    }

    async fn ask(router: &axum::Router, call: Call<'_>) -> Answer {
        let response = router.clone().oneshot(call.request()).await.unwrap();
        let (parts, body) = response.into_parts();
        let bytes = body.collect().await.unwrap().to_bytes();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: serde_json::from_slice(&bytes).unwrap_or_default(),
        }
    }

    async fn enter(&self, peer: &str, path: &str, name: &str, password: &str) -> Answer {
        let form = json!({ "name": name, "password": password });
        self.send(Call::new(peer, "POST", path).body(form)).await
    }

    async fn join(&self, name: &str) -> String {
        self.enter(PHONE, "/api/people", name, PASSWORD)
            .await
            .cookie()
    }

    async fn get(&self, cookie: &str, path: &str) -> Answer {
        self.send(Call::new(PHONE, "GET", path).header("cookie", cookie))
            .await
    }

    async fn post(&self, cookie: &str, path: &str, body: Value) -> Answer {
        let call = Call::new(PHONE, "POST", path).header("cookie", cookie);
        self.send(call.body(body)).await
    }

    fn drive_address(&self, part: &str) -> String {
        format!("/api/drives/{}/{part}", DriveKey::of(self.drive.path()))
    }

    fn in_vault(&self, path: &str) -> PathBuf {
        self.drive.path().join("Vaults").join(path)
    }
}

fn vault_address(name: &str, part: &str) -> String {
    format!("/api/drives/{}/{part}", VaultKey::of(name))
}

#[tokio::test]
async fn joining_makes_a_vault() {
    let fixture = Fixture::new();
    fixture.join("Ada").await;
    assert!(fixture.in_vault("Ada").is_dir());
}

#[tokio::test]
async fn a_person_sees_only_their_files_and_the_shared_files() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let answer = fixture.get(&cookie, "/api/drives").await;
    assert_eq!(
        answer.body,
        json!([{
            "id": VaultKey::of("Ada"), "name": "My files", "path": "",
            "total_bytes": null, "free_bytes": null, "shared": true, "writable": true, "vault": true,
            "place": "mine"
        }, {
            "id": VaultKey::SHARED, "name": "Shared", "path": "",
            "total_bytes": null, "free_bytes": null, "shared": true, "writable": true, "vault": true,
            "place": "shared"
        }])
    );
}

#[tokio::test]
async fn a_person_can_use_their_vault() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let body = json!({ "path": "", "name": "Trip" });
    let made = fixture
        .post(&cookie, &vault_address("Ada", "folders"), body)
        .await;
    let seen = fixture
        .get(&cookie, &vault_address("Ada", "items?path="))
        .await;
    assert_eq!(
        (made.status, &seen.body["items"][0]["name"]),
        (StatusCode::OK, &json!("Trip"))
    );
}

#[tokio::test]
async fn the_same_name_on_another_device_opens_the_same_vault() {
    let fixture = Fixture::new();
    fixture.join("Ada").await;
    fs::write(fixture.in_vault("Ada/notes.txt"), "hello").unwrap();
    let cookie = fixture
        .enter(LAPTOP, "/api/session", "ada", PASSWORD)
        .await
        .cookie();
    let seen = fixture
        .get(&cookie, &vault_address("Ada", "items?path="))
        .await;
    assert_eq!(seen.body["items"][0]["name"], json!("notes.txt"));
}

#[tokio::test]
async fn a_person_cannot_open_another_vault() {
    let fixture = Fixture::new();
    fixture.join("Ben").await;
    let cookie = fixture.join("Ada").await;
    let answer = fixture
        .get(&cookie, &vault_address("Ben", "items?path="))
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_person_cannot_open_a_shared_drive() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let address = fixture.drive_address("items?path=");
    assert_eq!(
        fixture.get(&cookie, &address).await.status,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn a_person_cannot_leave_their_vault_with_dots() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let answer = fixture
        .get(&cookie, &vault_address("Ada", "text?path=../../secret.txt"))
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[cfg(unix)]
#[tokio::test]
async fn a_person_cannot_leave_their_vault_with_a_link() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    std::os::unix::fs::symlink(fixture.drive.path(), fixture.in_vault("Ada/out")).unwrap();
    let answer = fixture
        .get(&cookie, &vault_address("Ada", "items?path=out"))
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_person_cannot_share_a_drive() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let body = json!({ "access": "read-write" });
    let answer = fixture
        .post(&cookie, &fixture.drive_address("share"), body)
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_person_cannot_share_their_vault() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let body = json!({ "access": "read-write" });
    let answer = fixture
        .post(&cookie, &vault_address("Ada", "share"), body)
        .await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_person_cannot_list_the_buckets() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let answer = fixture.get(&cookie, "/api/buckets").await;
    assert_eq!(answer.message(), "only an admin can do this");
}

#[tokio::test]
async fn a_person_cannot_list_the_mirrors() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let answer = fixture.get(&cookie, "/api/mirrors").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_person_hears_nothing_about_the_mirrors() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let call = Call::new(PHONE, "GET", "/api/mirrors/watch").header("cookie", &cookie);
    let response = fixture.web.clone().oneshot(call.request()).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let news = tokio::time::timeout(Duration::from_secs(2), response.into_body().frame()).await;
    assert!(news.is_err());
}

#[tokio::test]
async fn a_stranger_sees_no_drives() {
    let answer = Fixture::new()
        .send(Call::new(PHONE, "GET", "/api/drives"))
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_made_up_cookie_is_a_stranger() {
    let answer = Fixture::new()
        .get("sluice_session=abc", "/api/drives")
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_server_itself_is_admin_without_signing_in() {
    let answer = Fixture::new()
        .send(Call::new(SERVER, "GET", "/api/drives"))
        .await;
    assert_eq!(names(&answer.body), ["Shared", "Photos"]);
}

#[tokio::test]
async fn an_admin_on_the_server_who_signs_in_also_sees_their_files() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let call = Call::new(SERVER, "GET", "/api/drives").header("cookie", &cookie);
    let answer = fixture.send(call).await;
    assert_eq!(names(&answer.body), ["My files", "Shared", "Photos"]);
}

#[tokio::test]
async fn signing_in_on_the_server_does_not_give_admin_rights_to_the_name() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let call = Call::new(SERVER, "GET", "/api/session").header("cookie", &cookie);
    let here = fixture.send(call).await;
    let away = fixture.get(&cookie, "/api/session").await;
    assert_eq!(
        (&here.body["admin"], &away.body["admin"]),
        (&json!(true), &json!(false))
    );
}

#[tokio::test]
async fn a_made_up_cookie_on_the_server_gives_no_name() {
    let call = Call::new(SERVER, "GET", "/api/session").header("cookie", "sluice_session=abc");
    let answer = Fixture::new().send(call).await;
    assert_eq!(
        (&answer.body["admin"], &answer.body["name"]),
        (&json!(true), &json!(""))
    );
}

#[tokio::test]
async fn an_admin_without_a_name_signs_in_before_the_account_page() {
    let answer = Fixture::new()
        .send(Call::new(SERVER, "GET", "/account"))
        .await;
    assert_eq!(answer.place(), "/signin");
}

#[tokio::test]
async fn an_admin_without_a_name_can_open_the_sign_in_page() {
    let answer = Fixture::new()
        .send(Call::new(SERVER, "GET", "/signin"))
        .await;
    assert!(!answer.headers.contains_key("location"));
}

#[tokio::test]
async fn an_admin_with_a_name_does_not_see_the_sign_in_page() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let call = Call::new(SERVER, "GET", "/signin").header("cookie", &cookie);
    assert_eq!(fixture.send(call).await.place(), "/");
}

#[tokio::test]
async fn a_request_through_a_proxy_on_the_server_is_a_stranger() {
    let call = Call::new(SERVER, "GET", "/api/drives").header("x-forwarded-for", "100.64.0.9");
    assert_eq!(
        Fixture::new().send(call).await.status,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn a_person_who_becomes_an_admin_sees_the_drives() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let people = fixture.state.catalog().people();
    people.accounts().set_admin("Ada", true).unwrap();
    let answer = fixture.get(&cookie, "/api/drives").await;
    assert_eq!(names(&answer.body), ["My files", "Shared", "Photos"]);
}

#[tokio::test]
async fn a_folder_that_is_already_there_is_not_given_away() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.in_vault("Ada")).unwrap();
    let answer = fixture.enter(PHONE, "/api/people", "Ada", PASSWORD).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn a_name_cannot_lead_out_of_the_vaults() {
    let fixture = Fixture::new();
    let answer = fixture
        .enter(PHONE, "/api/people", "../Ada", PASSWORD)
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn nobody_can_join_before_the_vaults_are_set_up() {
    let fixture = Fixture::without_vaults();
    let answer = fixture.enter(PHONE, "/api/people", "Ada", PASSWORD).await;
    assert!(answer.message().contains("ask the person who runs it"));
}

#[tokio::test]
async fn no_account_is_made_when_the_vaults_drive_is_away() {
    let fixture = Fixture::new();
    fs::remove_dir(fixture.drive.path().join("Vaults")).unwrap();
    let answer = fixture.enter(PHONE, "/api/people", "Ada", PASSWORD).await;
    let people = fixture.state.catalog().people().accounts().people();
    assert_eq!(
        (answer.status, people.len()),
        (StatusCode::INTERNAL_SERVER_ERROR, 0)
    );
}

#[tokio::test]
async fn an_account_that_cannot_be_saved_leaves_no_folder() {
    let fixture = Fixture::new();
    fs::create_dir(fixture.settings.path().join("accounts.new")).unwrap();
    let answer = fixture.enter(PHONE, "/api/people", "Ada", PASSWORD).await;
    assert_eq!(
        (answer.status, fixture.in_vault("Ada").exists()),
        (StatusCode::INTERNAL_SERVER_ERROR, false)
    );
}

#[tokio::test]
async fn a_wrong_password_is_refused() {
    let fixture = Fixture::new();
    fixture.join("Ada").await;
    let answer = fixture
        .enter(PHONE, "/api/session", "Ada", "wrong word")
        .await;
    assert_eq!(answer.message(), "the name or the password is not right");
}

#[tokio::test]
async fn signing_out_ends_the_visit() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let call = Call::new(PHONE, "DELETE", "/api/session").header("cookie", &cookie);
    let gone = fixture.send(call).await;
    let answer = fixture.get(&cookie, "/api/drives").await;
    assert_eq!(
        (gone.cookie().as_str(), answer.status),
        ("sluice_session=", StatusCode::UNAUTHORIZED)
    );
}

#[tokio::test]
async fn a_person_can_change_their_password() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let body = json!({ "old_password": PASSWORD, "new_password": "another word" });
    let changed = fixture.post(&cookie, "/api/session/password", body).await;
    let answer = fixture
        .enter(LAPTOP, "/api/session", "Ada", "another word")
        .await;
    assert_eq!(
        (changed.status, answer.status),
        (StatusCode::NO_CONTENT, StatusCode::NO_CONTENT)
    );
}

#[tokio::test]
async fn a_stranger_cannot_change_a_password() {
    let fixture = Fixture::new();
    let body = json!({ "old_password": PASSWORD, "new_password": "another word" });
    let answer = fixture.post("other=1", "/api/session/password", body).await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn the_session_says_who_is_visiting() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let answer = fixture.get(&cookie, "/api/session").await;
    assert_eq!(
        answer.body,
        json!({ "name": "Ada", "admin": false, "vaults_ready": true, "network": false, "problem": "" })
    );
}

#[tokio::test]
async fn scripts_on_the_page_cannot_read_the_cookie() {
    let fixture = Fixture::new();
    let answer = fixture.enter(PHONE, "/api/people", "Ada", PASSWORD).await;
    let line = answer.headers["set-cookie"].to_str().unwrap();
    assert!(line.ends_with("Path=/; HttpOnly; SameSite=Lax"));
}

#[tokio::test]
async fn the_cookie_is_only_for_https_when_the_visit_is() {
    let form = json!({ "name": "Ada", "password": PASSWORD });
    let call = Call::new(SERVER, "POST", "/api/people")
        .header("x-forwarded-proto", "https")
        .body(form);
    let answer = Fixture::new().send(call).await;
    let line = answer.headers["set-cookie"].to_str().unwrap();
    assert!(line.ends_with("; Secure"));
}

#[tokio::test]
async fn a_stranger_is_sent_to_the_sign_in_page() {
    let answer = Fixture::new().send(Call::new(PHONE, "GET", "/")).await;
    assert_eq!(
        (answer.status, answer.place()),
        (StatusCode::SEE_OTHER, "/signin")
    );
}

#[tokio::test]
async fn a_person_is_sent_away_from_the_settings_page() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    assert_eq!(fixture.get(&cookie, "/settings/").await.place(), "/");
}

#[tokio::test]
async fn a_person_does_not_see_the_jobs_of_others() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let jobs = fixture.state.jobs();
    jobs.start(None, String::from("Copying secret.txt"));
    jobs.start(Some(VaultKey::of("Ben")), String::from("Copying ben.txt"));
    jobs.start(Some(VaultKey::of("Ada")), String::from("Copying ada.txt"));
    let answer = fixture.get(&cookie, "/api/jobs").await;
    let titles: Vec<&Value> = answer.body["jobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|job| &job["title"])
        .collect();
    assert_eq!(titles, [&json!("Copying ada.txt")]);
}

#[tokio::test]
async fn a_person_cannot_stop_the_job_of_another() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let job = fixture.state.jobs().start(None, String::from("Copying"));
    let address = format!("/api/jobs/{}", job.id);
    let call = Call::new(PHONE, "DELETE", &address).header("cookie", &cookie);
    assert_eq!(fixture.send(call).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_server_itself_may_use_the_bucket_port() {
    let fixture = Fixture::new();
    let call = Call::new(SERVER, "GET", "/photos");
    assert_eq!(Fixture::ask(&fixture.s3, call).await.status, StatusCode::OK);
}

#[tokio::test]
async fn a_listed_address_may_use_the_bucket_port() {
    let fixture = Fixture::new();
    let call = Call::new(LISTED, "GET", "/photos");
    assert_eq!(Fixture::ask(&fixture.s3, call).await.status, StatusCode::OK);
}

#[tokio::test]
async fn others_may_not_use_the_bucket_port() {
    let fixture = Fixture::new();
    let cookie = fixture.join("Ada").await;
    let call = Call::new(PHONE, "GET", "/photos").header("cookie", &cookie);
    assert_eq!(
        Fixture::ask(&fixture.s3, call).await.status,
        StatusCode::FORBIDDEN
    );
}

fn names(drives: &Value) -> Vec<&str> {
    let drives = drives.as_array().unwrap().iter();
    drives
        .map(|drive| drive["name"].as_str().unwrap())
        .collect()
}

fn shared_address(action: &str) -> String {
    format!("/api/drives/{}/{action}", VaultKey::SHARED)
}

#[tokio::test]
async fn everyone_sees_the_same_shared_files() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    let body = json!({ "path": "", "name": "Trip" });
    fixture.post(&ada, &shared_address("folders"), body).await;
    let seen = fixture.get(&bea, &shared_address("items?path=")).await;
    assert_eq!(seen.body["items"][0]["name"], "Trip");
}

#[tokio::test]
async fn a_visitor_without_an_account_cannot_open_the_shared_files() {
    let fixture = Fixture::new();
    let answer = fixture.get("other=1", &shared_address("items?path=")).await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

async fn send_notes(fixture: &Fixture, cookie: &str, action: &str, from: &str) -> StatusCode {
    let body = json!({ "action": action, "from": from, "paths": ["notes.txt"], "to": "" });
    let path = shared_address("transfer");
    fixture.post(cookie, &path, body).await.status
}

async fn wait_for(path: &std::path::Path) -> bool {
    let wait = async {
        while !path.is_file() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(30), wait)
        .await
        .is_ok()
}

#[tokio::test]
async fn a_person_can_copy_a_file_to_the_shared_files() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    fs::write(fixture.in_vault("Ada").join("notes.txt"), "mine").unwrap();
    let status = send_notes(&fixture, &ada, "copy", &VaultKey::of("Ada")).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert!(wait_for(&fixture.drive.path().join("Shared/notes.txt")).await);
    assert!(fixture.in_vault("Ada").join("notes.txt").is_file());
}

#[tokio::test]
async fn a_person_can_move_a_file_to_the_shared_files() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    fs::write(fixture.in_vault("Ada").join("notes.txt"), "mine").unwrap();
    send_notes(&fixture, &ada, "move", &VaultKey::of("Ada")).await;
    assert!(wait_for(&fixture.drive.path().join("Shared/notes.txt")).await);
    assert!(!fixture.in_vault("Ada").join("notes.txt").exists());
}

#[tokio::test]
async fn a_person_cannot_copy_from_the_vault_of_another_person() {
    let fixture = Fixture::new();
    fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    fs::write(fixture.in_vault("Ada").join("notes.txt"), "mine").unwrap();
    let status = send_notes(&fixture, &bea, "copy", &VaultKey::of("Ada")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_person_cannot_copy_from_a_drive() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let drive = DriveKey::of(fixture.drive.path());
    let status = send_notes(&fixture, &ada, "copy", &drive).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_job_in_the_shared_files_shows_only_for_its_person() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    fs::write(fixture.in_vault("Ada").join("notes.txt"), "mine").unwrap();
    send_notes(&fixture, &ada, "copy", &VaultKey::of("Ada")).await;
    let hers = fixture.get(&ada, "/api/jobs").await;
    let others = fixture.get(&bea, "/api/jobs").await;
    assert_eq!(hers.body["jobs"].as_array().unwrap().len(), 1);
    assert_eq!(others.body["jobs"].as_array().unwrap().len(), 0);
}

fn file_names(answer: &Answer) -> Vec<&str> {
    let files = answer.body.as_array().unwrap().iter();
    files
        .map(|file| file["item"]["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn recent_shows_own_and_shared_files_with_the_newest_first() {
    let fixture = Fixture::new();
    let ada = fixture.join("Ada").await;
    let old = fixture.in_vault("Ada").join("old.txt");
    fs::create_dir(fixture.drive.path().join("Shared/Trip")).unwrap();
    fs::write(&old, "old").unwrap();
    fs::write(fixture.drive.path().join("Shared/Trip/new.txt"), "new").unwrap();
    let file = fs::File::options().write(true).open(&old).unwrap();
    file.set_modified(std::time::UNIX_EPOCH + Duration::from_secs(1_000))
        .unwrap();
    let recent = fixture.get(&ada, "/api/recent").await;
    assert_eq!(file_names(&recent), ["new.txt", "old.txt"]);
    assert_eq!(recent.body[0]["folder"], "Trip");
    assert_eq!(recent.body[0]["place"], "Shared");
}

#[tokio::test]
async fn recent_never_shows_the_files_of_another_person() {
    let fixture = Fixture::new();
    fixture.join("Ada").await;
    let bea = fixture.join("Bea").await;
    fs::write(fixture.in_vault("Ada").join("diary.txt"), "mine").unwrap();
    fs::write(fixture.in_vault("Bea").join(".hidden"), "mine").unwrap();
    let recent = fixture.get(&bea, "/api/recent").await;
    assert!(file_names(&recent).is_empty());
}

#[tokio::test]
async fn recent_needs_a_sign_in() {
    let recent = Fixture::new().get("other=1", "/api/recent").await;
    assert_eq!(recent.status, StatusCode::UNAUTHORIZED);
}
