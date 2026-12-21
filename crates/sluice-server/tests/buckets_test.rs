use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_accounts::AddressRange;
use sluice_s3::AwsFiles;
use sluice_server::{
    BucketBoard, ConfigFile, DriveAccess, DriveCatalog, DriveKey, NetworkFolders, ServerConfig,
    ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use sluice_test_server::TestServer;
use tempfile::TempDir;
use tower::ServiceExt;

struct Answer {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

struct Fixture {
    router: axum::Router,
    drive: TempDir,
    settings: TempDir,
    aws: TempDir,
    server: TestServer,
}

const LOCAL: &str = "127.0.0.1:50000";
const OTHER: &str = "192.168.1.5:50000";

impl Fixture {
    async fn new() -> Self {
        Self::with_admins(Self::local()).await
    }

    fn local() -> Vec<AddressRange> {
        vec![AddressRange::parse("127.0.0.1").unwrap()]
    }

    async fn with_admins(admin_from: Vec<AddressRange>) -> Self {
        Self::build(admin_from, false).await
    }

    async fn with_account() -> Self {
        Self::build(Self::local(), true).await
    }

    async fn build(admin_from: Vec<AddressRange>, account: bool) -> Self {
        let drive = TempDir::new().unwrap();
        fs::create_dir_all(drive.path().join("Photos").join("Beach")).unwrap();
        fs::write(drive.path().join("Photos").join("a.jpg"), "aaa").unwrap();
        fs::write(
            drive.path().join("Photos").join("Beach").join("b.jpg"),
            "bb",
        )
        .unwrap();
        fs::write(drive.path().join("Photos").join(".DS_Store"), "x").unwrap();
        fs::write(drive.path().join("notes.txt"), "hello world").unwrap();
        let settings = TempDir::new().unwrap();
        let server = TestServer::start().await;
        let config = ServerConfig {
            listen: None,
            s3_listen: None,
            hosts: Vec::new(),
            admin_from,
            people_from: None,
            people: sluice_server::PeopleSetup::default(),
            connected_buckets: Vec::new(),
            shared_drives: vec![SharedDrive {
                path: drive.path().to_path_buf(),
                access: DriveAccess::ReadWrite,
            }],
        };
        let aws = TempDir::new().unwrap();
        TestServer::write_profiles(
            aws.path(),
            &[("default", TestServer::SECRET), ("wrong", "wrong-secret")],
        );
        let endpoints = format!(
            "[default]\nendpoint_url = {0}\n[profile wrong]\nendpoint_url = {0}\n",
            server.endpoint
        );
        fs::write(
            aws.path().join("config"),
            [String::new(), endpoints][usize::from(account)].clone(),
        )
        .unwrap();
        let board = BucketBoard::new(
            Some(Self::config_path(&settings)),
            Vec::new(),
            AwsFiles::in_folder(aws.path()),
        );
        let state = ServerState::new(
            DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()])),
            VolumeSource::fixed(Vec::new()),
        )
        .with_buckets(board);
        let options = ServerOptions {
            listen: "127.0.0.1:8080".parse().unwrap(),
            s3_listen: "127.0.0.1:9000".parse().unwrap(),
            web: PathBuf::from("."),
            hosts: Vec::new(),
            config: None,
        };
        Self {
            router: WebApp::router(&options, state),
            drive,
            settings,
            aws,
            server,
        }
    }

    fn config_path(settings: &TempDir) -> PathBuf {
        settings.path().join("server.json")
    }

    fn drive_id(&self) -> String {
        DriveKey::of(self.drive.path())
    }

    async fn send_from(&self, peer: &str, method: &str, address: &str, body: Value) -> Answer {
        let mut request = Request::builder()
            .method(method)
            .uri(address)
            .header("host", "localhost:8080")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let peer: SocketAddr = peer.parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec();
        Answer {
            status,
            headers,
            body,
        }
    }

    async fn send(&self, method: &str, address: &str, body: Value) -> Answer {
        self.send_from(LOCAL, method, address, body).await
    }

    fn bucket_form(&self, bucket: &str) -> Value {
        json!({
            "name": "Backup",
            "endpoint": self.server.endpoint,
            "region": "us-east-1",
            "bucket": bucket,
        })
    }

    async fn connect(&self) -> String {
        let answer = self
            .send("POST", "/api/buckets", self.bucket_form(TestServer::BUCKET))
            .await;
        assert_eq!(answer.status, StatusCode::CREATED);
        json_of(&answer)["id"].as_str().unwrap().to_string()
    }

    async fn copy(&self, from: &str, paths: Value, to: &str, folder: &str, clash: &str) -> Answer {
        let body =
            json!({"from": from, "paths": paths, "to": to, "folder": folder, "clash": clash});
        self.send("POST", "/api/copy", body).await
    }

    async fn finished(&self) -> Value {
        for _ in 0..1200 {
            let jobs = json_of(&self.send("GET", "/api/jobs", Value::Null).await);
            let job = jobs["jobs"][0].clone();
            if job["state"] != "running" {
                return job;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("the job did not finish");
    }

    async fn upload_all(&self, bucket: &str) {
        let answer = self
            .copy(
                &self.drive_id(),
                json!(["Photos", "notes.txt"]),
                bucket,
                "",
                "ask",
            )
            .await;
        assert_eq!(answer.status, StatusCode::ACCEPTED);
        assert_eq!(self.finished().await["state"], "done");
        self.send("POST", "/api/jobs/clear", Value::Null).await;
    }

    async fn names_in(&self, bucket: &str, path: &str) -> Vec<String> {
        let address = format!("/api/drives/{bucket}/items?path={path}");
        let folder = json_of(&self.send("GET", &address, Value::Null).await);
        let mut names: Vec<String> = folder["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_string())
            .collect();
        names.sort();
        names
    }
}

fn json_of(answer: &Answer) -> Value {
    serde_json::from_slice(&answer.body).unwrap_or(Value::Null)
}

#[tokio::test(flavor = "multi_thread")]
async fn no_buckets_at_the_start() {
    let fixture = Fixture::new().await;
    let answer = fixture.send("GET", "/api/buckets", Value::Null).await;
    assert_eq!(json_of(&answer), json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_server_may_read_the_settings() {
    let fixture = Fixture::new().await;
    let local = fixture
        .send("GET", "/api/buckets/settings", Value::Null)
        .await;
    let other = fixture
        .send_from(OTHER, "GET", "/api/buckets/settings", Value::Null)
        .await;
    assert_eq!(json_of(&local)["local"], json!(true));
    assert_eq!(other.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_list_the_profile_names_only() {
    let fixture = Fixture::new().await;
    let answer = fixture
        .send("GET", "/api/buckets/settings", Value::Null)
        .await;
    assert_eq!(json_of(&answer)["profiles"], json!(["default", "wrong"]));
    assert!(!String::from_utf8_lossy(&answer.body).contains(TestServer::SECRET));
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_name_the_credentials_file() {
    let fixture = Fixture::new().await;
    let answer = fixture
        .send("GET", "/api/buckets/settings", Value::Null)
        .await;
    let file = fixture.aws.path().join("credentials").display().to_string();
    assert_eq!(json_of(&answer)["credentials_file"], json!(file));
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_with_an_unknown_profile_explains_the_credentials_file() {
    let fixture = Fixture::new().await;
    let mut form = fixture.bucket_form(TestServer::BUCKET);
    form["profile"] = json!("work");
    let answer = fixture.send("POST", "/api/buckets", form).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8_lossy(&answer.body).contains("[work]"));
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_with_a_named_profile_saves_its_name() {
    let fixture = Fixture::new().await;
    TestServer::write_profiles(fixture.aws.path(), &[("home", TestServer::SECRET)]);
    let mut form = fixture.bucket_form(TestServer::BUCKET);
    form["profile"] = json!("home");
    let answer = fixture.send("POST", "/api/buckets", form).await;
    assert_eq!(answer.status, StatusCode::CREATED);
    let config = ConfigFile::load(&Fixture::config_path(&fixture.settings)).unwrap();
    assert_eq!(config.connected_buckets[0].profile, "home");
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_lists_the_bucket_and_saves_the_settings_without_the_secret() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let listed = json_of(&fixture.send("GET", "/api/buckets", Value::Null).await);
    assert_eq!(listed[0]["id"], id);
    assert_eq!(listed[0]["name"], "Backup");
    assert_eq!(listed[0]["bucket"], TestServer::BUCKET);
    let saved = fs::read_to_string(Fixture::config_path(&fixture.settings)).unwrap();
    assert!(saved.contains("\"profile\": \"default\""));
    assert!(!saved.contains(TestServer::KEY_ID));
    assert!(!saved.contains(TestServer::SECRET));
    let config = ConfigFile::load(&Fixture::config_path(&fixture.settings)).unwrap();
    assert_eq!(config.connected_buckets.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_keeps_the_shared_drives_in_the_settings_file() {
    let fixture = Fixture::new().await;
    let path = Fixture::config_path(&fixture.settings);
    fs::write(
        &path,
        r#"{"shared_drives":[{"path":"/tmp","access":"read-only"}]}"#,
    )
    .unwrap();
    fixture.connect().await;
    let config = ConfigFile::load(&path).unwrap();
    assert_eq!(config.shared_drives[0].path, PathBuf::from("/tmp"));
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_creates_a_missing_bucket() {
    let fixture = Fixture::new().await;
    let answer = fixture
        .send("POST", "/api/buckets", fixture.bucket_form("brand-new"))
        .await;
    assert_eq!(answer.status, StatusCode::CREATED);
    let id = json_of(&answer)["id"].as_str().unwrap().to_string();
    assert_eq!(fixture.names_in(&id, "").await, Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_from_another_computer_is_refused() {
    let fixture = Fixture::new().await;
    let form = fixture.bucket_form(TestServer::BUCKET);
    let answer = fixture.send_from(OTHER, "POST", "/api/buckets", form).await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_with_a_wrong_secret_is_refused_and_not_saved() {
    let fixture = Fixture::new().await;
    let mut form = fixture.bucket_form(TestServer::BUCKET);
    form["profile"] = json!("wrong");
    let answer = fixture.send("POST", "/api/buckets", form).await;
    assert_eq!(answer.status, StatusCode::BAD_GATEWAY);
    let listed = json_of(&fixture.send("GET", "/api/buckets", Value::Null).await);
    assert_eq!(listed, json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_checks_the_endpoint() {
    let fixture = Fixture::new().await;
    let mut form = fixture.bucket_form(TestServer::BUCKET);
    form["endpoint"] = json!("ftp://example.com");
    let answer = fixture.send("POST", "/api/buckets", form).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(
        json_of(&answer)["message"]
            .as_str()
            .unwrap()
            .contains("https://")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn connect_checks_the_bucket_name() {
    let fixture = Fixture::new().await;
    let answer = fixture
        .send("POST", "/api/buckets", fixture.bucket_form("Bad_Name"))
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn remove_forgets_the_bucket() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let answer = fixture
        .send("DELETE", &format!("/api/buckets/{id}"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    let listed = json_of(&fixture.send("GET", "/api/buckets", Value::Null).await);
    assert_eq!(listed, json!([]));
    let config = ConfigFile::load(&Fixture::config_path(&fixture.settings)).unwrap();
    assert!(config.connected_buckets.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn remove_from_another_computer_is_refused() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let answer = fixture
        .send_from(OTHER, "DELETE", &format!("/api/buckets/{id}"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_bucket_place_is_not_found() {
    let fixture = Fixture::new().await;
    let answer = fixture
        .send("GET", "/api/drives/bucket-nothing/items?path=", Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_to_a_bucket_sends_files_and_folders() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    assert_eq!(fixture.names_in(&id, "").await, vec!["Photos", "notes.txt"]);
    assert_eq!(
        fixture.names_in(&id, "Photos").await,
        vec!["Beach", "a.jpg"]
    );
    assert_eq!(fixture.names_in(&id, "Photos/Beach").await, vec!["b.jpg"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_to_a_bucket_shows_the_total_size() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let answer = fixture
        .copy(&fixture.drive_id(), json!(["Photos"]), &id, "", "ask")
        .await;
    assert_eq!(json_of(&answer)["title"], "Copy Photos to Backup");
    let job = fixture.finished().await;
    assert_eq!(job["total_bytes"], 5);
    assert_eq!(job["done_bytes"], 5);
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_to_a_bucket_asks_about_names_in_use() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let answer = fixture
        .copy(
            &fixture.drive_id(),
            json!(["Photos", "notes.txt"]),
            &id,
            "",
            "ask",
        )
        .await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert_eq!(json_of(&answer)["clashes"], json!(["Photos", "notes.txt"]));
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_to_a_bucket_can_keep_both() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    fixture
        .copy(
            &fixture.drive_id(),
            json!(["notes.txt"]),
            &id,
            "",
            "keep_both",
        )
        .await;
    fixture.finished().await;
    assert_eq!(
        fixture.names_in(&id, "").await,
        vec!["Photos", "notes 2.txt", "notes.txt"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_to_a_bucket_can_skip() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    fixture
        .copy(&fixture.drive_id(), json!(["notes.txt"]), &id, "", "skip")
        .await;
    assert_eq!(fixture.finished().await["total_bytes"], 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_into_a_bucket_folder() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture
        .copy(
            &fixture.drive_id(),
            json!(["notes.txt"]),
            &id,
            "Inbox/Today",
            "ask",
        )
        .await;
    fixture.finished().await;
    assert_eq!(
        fixture.names_in(&id, "Inbox/Today").await,
        vec!["notes.txt"]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bucket_files_can_be_read_whole() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let address = format!("/api/drives/{id}/file?path=notes.txt");
    let whole = fixture.send("GET", &address, Value::Null).await;
    assert_eq!(whole.status, StatusCode::OK);
    assert_eq!(whole.body, b"hello world");
    assert_eq!(whole.headers["content-type"], "text/plain");
}

#[tokio::test(flavor = "multi_thread")]
async fn bucket_files_answer_ranges() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let request = Request::builder()
        .uri(format!("/api/drives/{id}/file?path=notes.txt"))
        .header("host", "localhost:8080")
        .header("range", "bytes=6-10")
        .body(Body::empty())
        .unwrap();
    let response = fixture
        .router
        .clone()
        .layer(axum::Extension(ConnectInfo(
            LOCAL.parse::<SocketAddr>().unwrap(),
        )))
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(response.headers()["content-range"], "bytes 6-10/11");
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"world");
}

#[tokio::test(flavor = "multi_thread")]
async fn bucket_files_can_be_downloaded() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let address = format!("/api/drives/{id}/file?path=notes.txt&download=true");
    let answer = fixture.send("GET", &address, Value::Null).await;
    let disposition = answer.headers["content-disposition"].to_str().unwrap();
    assert!(disposition.starts_with("attachment"));
}

#[tokio::test(flavor = "multi_thread")]
async fn bucket_text_is_shown() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let address = format!("/api/drives/{id}/text?path=notes.txt");
    let answer = json_of(&fixture.send("GET", &address, Value::Null).await);
    assert_eq!(
        answer,
        json!({"text": "hello world", "truncated": false, "size_bytes": 11})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_missing_bucket_file_is_not_found() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let address = format!("/api/drives/{id}/file?path=none.txt");
    let answer = fixture.send("GET", &address, Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bad_bucket_path_is_refused() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let address = format!("/api/drives/{id}/items?path=../x");
    let answer = fixture.send("GET", &address, Value::Null).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn bucket_places_are_read_only_for_other_actions() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let address = format!("/api/drives/{id}/folders");
    let answer = fixture
        .send("POST", &address, json!({"path": "", "name": "New"}))
        .await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_from_a_bucket_brings_files_and_folders() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    fs::create_dir(fixture.drive.path().join("Restored")).unwrap();
    let answer = fixture
        .copy(
            &id,
            json!(["Photos", "notes.txt"]),
            &fixture.drive_id(),
            "Restored",
            "ask",
        )
        .await;
    assert_eq!(answer.status, StatusCode::ACCEPTED);
    let job = fixture.finished().await;
    assert_eq!(job["state"], "done");
    let restored = fixture.drive.path().join("Restored");
    assert_eq!(
        fs::read_to_string(restored.join("notes.txt")).unwrap(),
        "hello world"
    );
    assert_eq!(
        fs::read_to_string(restored.join("Photos").join("Beach").join("b.jpg")).unwrap(),
        "bb"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_from_a_bucket_into_a_missing_folder_is_refused() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let answer = fixture
        .copy(
            &id,
            json!(["notes.txt"]),
            &fixture.drive_id(),
            "Nowhere",
            "ask",
        )
        .await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_from_a_bucket_asks_about_names_in_use() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    let answer = fixture
        .copy(&id, json!(["notes.txt"]), &fixture.drive_id(), "", "ask")
        .await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert_eq!(json_of(&answer)["clashes"], json!(["notes.txt"]));
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_from_a_bucket_can_replace_and_trash_the_old_file() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    fs::write(fixture.drive.path().join("notes.txt"), "old text").unwrap();
    fixture
        .copy(
            &id,
            json!(["notes.txt"]),
            &fixture.drive_id(),
            "",
            "replace",
        )
        .await;
    assert_eq!(fixture.finished().await["state"], "done");
    assert_eq!(
        fs::read_to_string(fixture.drive.path().join("notes.txt")).unwrap(),
        "hello world"
    );
    let trash = json_of(
        &fixture
            .send(
                "GET",
                &format!("/api/drives/{}/trash", fixture.drive_id()),
                Value::Null,
            )
            .await,
    );
    assert_eq!(trash[0]["path"], "notes.txt");
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_from_a_bucket_can_keep_both() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    fixture.upload_all(&id).await;
    fixture
        .copy(
            &id,
            json!(["notes.txt"]),
            &fixture.drive_id(),
            "",
            "keep_both",
        )
        .await;
    fixture.finished().await;
    assert_eq!(
        fs::read_to_string(fixture.drive.path().join("notes 2.txt")).unwrap(),
        "hello world"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_between_two_drives_is_refused_here() {
    let fixture = Fixture::new().await;
    let drive = fixture.drive_id();
    let answer = fixture
        .copy(&drive, json!(["notes.txt"]), &drive, "Photos", "ask")
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bucket_place_watch_stays_open_quietly() {
    let fixture = Fixture::new().await;
    let id = fixture.connect().await;
    let request = Request::builder()
        .uri(format!("/api/drives/{id}/watch?path="))
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = fixture
        .router
        .clone()
        .layer(axum::Extension(ConnectInfo(
            LOCAL.parse::<SocketAddr>().unwrap(),
        )))
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/event-stream");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listed_network_may_change_settings() {
    let networks = vec![AddressRange::parse("192.168.1.0/24").unwrap()];
    let fixture = Fixture::with_admins(networks).await;
    let answer = fixture
        .send_from(OTHER, "GET", "/api/buckets/settings", Value::Null)
        .await;
    assert_eq!(json_of(&answer)["local"], json!(true));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unlisted_address_may_not_change_settings() {
    let networks = vec![AddressRange::parse("10.0.0.0/8").unwrap()];
    let fixture = Fixture::with_admins(networks).await;
    let answer = fixture
        .send_from(OTHER, "GET", "/api/buckets/settings", Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listed_address_may_connect_a_bucket() {
    let networks = vec![AddressRange::parse("192.168.1.5").unwrap()];
    let fixture = Fixture::with_admins(networks).await;
    let form = fixture.bucket_form(TestServer::BUCKET);
    let answer = fixture.send_from(OTHER, "POST", "/api/buckets", form).await;
    assert_eq!(answer.status, StatusCode::CREATED);
}

async fn refreshed() -> (Fixture, Vec<Value>) {
    let fixture = Fixture::with_account().await;
    let answer = fixture
        .send("POST", "/api/buckets/refresh", Value::Null)
        .await;
    let views = json_of(&answer).as_array().unwrap().clone();
    (fixture, views)
}

#[tokio::test(flavor = "multi_thread")]
async fn account_buckets_show_after_a_refresh() {
    let (_fixture, views) = refreshed().await;
    assert_eq!(views[0]["bucket"], json!(TestServer::BUCKET));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_bucket_is_marked_automatic() {
    let (_fixture, views) = refreshed().await;
    assert_eq!(views[0]["automatic"], json!(true));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_bucket_names_its_profile() {
    let (_fixture, views) = refreshed().await;
    assert_eq!(views[0]["profile"], json!("default"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_whose_keys_fail_shows_no_bucket() {
    let (_fixture, views) = refreshed().await;
    assert_eq!(views.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_refresh_is_kept_for_the_list() {
    let (fixture, _views) = refreshed().await;
    let answer = fixture.send("GET", "/api/buckets", Value::Null).await;
    assert_eq!(json_of(&answer).as_array().unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_that_fails_is_named_in_the_settings() {
    let (fixture, _views) = refreshed().await;
    let answer = fixture
        .send("GET", "/api/buckets/settings", Value::Null)
        .await;
    assert_eq!(json_of(&answer)["problems"][0]["profile"], json!("wrong"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_profile_problem_explains_the_keys() {
    let (fixture, _views) = refreshed().await;
    let answer = fixture
        .send("GET", "/api/buckets/settings", Value::Null)
        .await;
    let message = json_of(&answer)["problems"][0]["message"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(message.contains("keys"));
}

#[tokio::test(flavor = "multi_thread")]
async fn before_a_refresh_there_are_no_problems() {
    let fixture = Fixture::with_account().await;
    let answer = fixture
        .send("GET", "/api/buckets/settings", Value::Null)
        .await;
    assert_eq!(json_of(&answer)["problems"], json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_bucket_can_be_opened() {
    let (fixture, views) = refreshed().await;
    let id = views[0]["id"].as_str().unwrap();
    let answer = fixture
        .send("GET", &format!("/api/drives/{id}/items?path="), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_bucket_cannot_be_disconnected() {
    let (fixture, views) = refreshed().await;
    let id = views[0]["id"].as_str().unwrap();
    let answer = fixture
        .send("DELETE", &format!("/api/buckets/{id}"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_refusal_names_the_profile() {
    let (fixture, views) = refreshed().await;
    let id = views[0]["id"].as_str().unwrap();
    let answer = fixture
        .send("DELETE", &format!("/api/buckets/{id}"), Value::Null)
        .await;
    assert!(String::from_utf8_lossy(&answer.body).contains("AWS profile"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bucket_connected_by_hand_shows_once() {
    let fixture = Fixture::with_account().await;
    let form = fixture.bucket_form(TestServer::BUCKET);
    fixture.send("POST", "/api/buckets", form).await;
    let answer = fixture
        .send("POST", "/api/buckets/refresh", Value::Null)
        .await;
    assert_eq!(json_of(&answer).as_array().unwrap().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_bucket_connected_by_hand_wins() {
    let fixture = Fixture::with_account().await;
    let form = fixture.bucket_form(TestServer::BUCKET);
    fixture.send("POST", "/api/buckets", form).await;
    let answer = fixture
        .send("POST", "/api/buckets/refresh", Value::Null)
        .await;
    assert_eq!(json_of(&answer)[0]["automatic"], json!(false));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stranger_may_not_refresh_the_list() {
    let fixture = Fixture::with_account().await;
    let answer = fixture
        .send_from(OTHER, "POST", "/api/buckets/refresh", Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}
