use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_s3::AwsFiles;
use wharf_server::{
    BucketBoard, DriveAccess, DriveCatalog, DriveKey, MirrorHost, NetworkFolders, ServerConfig,
    ServerOptions, ServerState, SharedDrive, VolumeSource, WebApp,
};
use wharf_test_server::TestServer;

struct Answer {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

struct Fixture {
    router: axum::Router,
    drive: TempDir,
    _settings: TempDir,
    _aws: TempDir,
    server: TestServer,
}

const LOCAL: &str = "127.0.0.1:50000";
const OTHER: &str = "192.168.1.5:50000";

impl Fixture {
    async fn new() -> Self {
        let drive = TempDir::new().unwrap();
        fs::create_dir_all(drive.path().join("Photos")).unwrap();
        fs::write(drive.path().join("Photos").join("a.jpg"), "aaa").unwrap();
        fs::write(drive.path().join("notes.txt"), "hello world").unwrap();
        fs::create_dir(drive.path().join(".wharf-trash")).unwrap();
        fs::write(drive.path().join(".wharf-trash").join("old.txt"), "old").unwrap();
        let settings = TempDir::new().unwrap();
        let config_path = settings.path().join("server.json");
        let server = TestServer::start().await;
        let config = ServerConfig {
            listen: None,
            s3_listen: None,
            hosts: Vec::new(),
            admin_from: vec![wharf_accounts::AddressRange::parse("127.0.0.1").unwrap()],
            people_from: None,
            people: wharf_server::PeopleSetup::default(),
            connected_buckets: Vec::new(),
            shared_drives: vec![SharedDrive {
                path: drive.path().to_path_buf(),
                access: DriveAccess::ReadWrite,
            }],
        };
        let aws = TempDir::new().unwrap();
        TestServer::write_profiles(aws.path(), &[("default", TestServer::SECRET)]);
        let board = BucketBoard::new(
            Some(config_path.clone()),
            Vec::new(),
            AwsFiles::in_folder(aws.path()),
        );
        let host = MirrorHost::open(&config_path, AwsFiles::in_folder(aws.path())).unwrap();
        let state = ServerState::new(
            DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()])),
            VolumeSource::fixed(Vec::new()),
        )
        .with_buckets(board)
        .with_mirrors(host);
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
            _settings: settings,
            _aws: aws,
            server,
        }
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

    async fn connect(&self) -> String {
        let form = json!({
            "name": "Backup",
            "endpoint": self.server.endpoint,
            "region": "us-east-1",
            "bucket": TestServer::BUCKET,
        });
        let answer = self.send("POST", "/api/buckets", form).await;
        json_of(&answer)["id"].as_str().unwrap().to_string()
    }

    async fn mirror(&self, bucket: &str) -> Answer {
        let body = json!({"drive": self.drive_id(), "bucket": bucket});
        self.send("POST", "/api/mirrors", body).await
    }

    async fn mirrors(&self) -> Value {
        json_of(&self.send("GET", "/api/mirrors", Value::Null).await)["mirrors"].clone()
    }

    async fn settled(&self, uploaded: u64) -> Value {
        for _ in 0..300 {
            let mirror = self.mirrors().await[0].clone();
            if mirror["state"] == "idle" && mirror["uploaded"].as_u64() >= Some(uploaded) {
                return mirror;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("the mirror did not settle: {}", self.mirrors().await);
    }

    async fn mirrored(&self) -> (String, String) {
        let bucket = self.connect().await;
        let answer = self.mirror(&bucket).await;
        assert_eq!(answer.status, StatusCode::CREATED);
        self.settled(2).await;
        let id = self.mirrors().await[0]["id"].as_str().unwrap().to_string();
        (bucket, id)
    }

    async fn wait_for_name(&self, bucket: &str, name: &str) {
        for _ in 0..300 {
            if self.names_in(bucket, "").await.contains(&name.to_string()) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    async fn names_in(&self, bucket: &str, path: &str) -> Vec<String> {
        let address = format!("/api/drives/{bucket}/items?path={path}");
        let folder = json_of(&self.send("GET", &address, Value::Null).await);
        let mut names: Vec<String> = folder["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|item| item["hidden"] == false)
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
async fn no_mirrors_at_the_start() {
    let fixture = Fixture::new().await;
    assert_eq!(fixture.mirrors().await, json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_copies_the_drive_to_the_bucket() {
    let fixture = Fixture::new().await;
    let (bucket, _) = fixture.mirrored().await;
    assert_eq!(
        fixture.names_in(&bucket, "").await,
        vec!["Photos", "notes.txt"]
    );
    assert_eq!(fixture.names_in(&bucket, "Photos").await, vec!["a.jpg"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_names_its_drive_and_bucket() {
    let fixture = Fixture::new().await;
    fixture.mirrored().await;
    let mirror = fixture.mirrors().await[0].clone();
    assert_eq!(mirror["drive_id"], fixture.drive_id());
    assert!(
        mirror["bucket_text"]
            .as_str()
            .unwrap()
            .contains(TestServer::BUCKET)
    );
    assert_eq!(mirror["paused"], false);
    assert_eq!(mirror["bucket_name"], "Backup");
}

#[tokio::test(flavor = "multi_thread")]
async fn sync_now_sends_new_files() {
    let fixture = Fixture::new().await;
    let (bucket, id) = fixture.mirrored().await;
    fs::write(fixture.drive.path().join("new.txt"), "new").unwrap();
    let answer = fixture
        .send("POST", &format!("/api/mirrors/{id}/sync"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::OK);
    fixture.wait_for_name(&bucket, "new.txt").await;
    assert!(
        fixture
            .names_in(&bucket, "")
            .await
            .contains(&String::from("new.txt"))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_from_another_computer_is_refused() {
    let fixture = Fixture::new().await;
    let bucket = fixture.connect().await;
    let body = json!({"drive": fixture.drive_id(), "bucket": bucket});
    let answer = fixture.send_from(OTHER, "POST", "/api/mirrors", body).await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_needs_an_empty_bucket() {
    let fixture = Fixture::new().await;
    let bucket = fixture.connect().await;
    let copy = json!({"from": fixture.drive_id(), "paths": ["notes.txt"], "to": bucket, "folder": "", "clash": "ask"});
    fixture.send("POST", "/api/copy", copy).await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let answer = fixture.mirror(&bucket).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(
        json_of(&answer)["message"]
            .as_str()
            .unwrap()
            .contains("already holds files")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn copy_into_a_mirror_bucket_is_refused() {
    let fixture = Fixture::new().await;
    let (bucket, _) = fixture.mirrored().await;
    let copy = json!({"from": fixture.drive_id(), "paths": ["notes.txt"], "to": bucket, "folder": "", "clash": "keep_both"});
    let answer = fixture.send("POST", "/api/copy", copy).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_bucket_cannot_be_disconnected() {
    let fixture = Fixture::new().await;
    let (bucket, _) = fixture.mirrored().await;
    let answer = fixture
        .send("DELETE", &format!("/api/buckets/{bucket}"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
}

#[tokio::test(flavor = "multi_thread")]
async fn stopping_a_mirror_frees_the_bucket() {
    let fixture = Fixture::new().await;
    let (bucket, id) = fixture.mirrored().await;
    let stopped = fixture
        .send("DELETE", &format!("/api/mirrors/{id}"), Value::Null)
        .await;
    assert_eq!(json_of(&stopped)["mirrors"], json!([]));
    let answer = fixture
        .send("DELETE", &format!("/api/buckets/{bucket}"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
}

#[tokio::test(flavor = "multi_thread")]
async fn stopping_from_another_computer_is_refused() {
    let fixture = Fixture::new().await;
    let (_, id) = fixture.mirrored().await;
    let answer = fixture
        .send_from(OTHER, "DELETE", &format!("/api/mirrors/{id}"), Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_can_pause() {
    let fixture = Fixture::new().await;
    let (_, id) = fixture.mirrored().await;
    let answer = fixture
        .send(
            "POST",
            &format!("/api/mirrors/{id}/pause"),
            json!({"paused": true}),
        )
        .await;
    assert_eq!(json_of(&answer)["mirrors"][0]["paused"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_mirror_is_not_found() {
    let fixture = Fixture::new().await;
    let answer = fixture
        .send("POST", "/api/mirrors/p99/sync", Value::Null)
        .await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn restore_needs_an_empty_drive() {
    let fixture = Fixture::new().await;
    let (_, id) = fixture.mirrored().await;
    let body = json!({"drive": fixture.drive_id()});
    let answer = fixture
        .send("POST", &format!("/api/mirrors/{id}/restore"), body)
        .await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test(flavor = "multi_thread")]
async fn mirrors_can_be_watched() {
    let fixture = Fixture::new().await;
    let request = Request::builder()
        .uri("/api/mirrors/watch")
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
    assert_eq!(response.headers()["content-type"], "text/event-stream");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_mirror_list_is_json() {
    let fixture = Fixture::new().await;
    let answer = fixture.send("GET", "/api/mirrors", Value::Null).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.headers.contains_key("content-type"));
}

#[tokio::test(flavor = "multi_thread")]
async fn mirrors_that_are_still_opening_say_so() {
    let state = ServerState::new(
        DriveCatalog::new(
            ServerConfig {
                listen: None,
                s3_listen: None,
                hosts: Vec::new(),
                admin_from: vec![wharf_accounts::AddressRange::parse("127.0.0.1").unwrap()],
                people_from: None,
                people: wharf_server::PeopleSetup::default(),
                connected_buckets: Vec::new(),
                shared_drives: Vec::new(),
            },
            NetworkFolders::fixed(vec![std::env::temp_dir()]),
        ),
        VolumeSource::fixed(Vec::new()),
    );
    let options = ServerOptions {
        listen: "127.0.0.1:8080".parse().unwrap(),
        s3_listen: "127.0.0.1:9000".parse().unwrap(),
        web: PathBuf::from("."),
        hosts: Vec::new(),
        config: None,
    };
    let mut request = Request::builder()
        .method("POST")
        .uri("/api/mirrors/pair-1/sync")
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let peer: SocketAddr = LOCAL.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let response = WebApp::router(&options, state)
        .oneshot(request)
        .await
        .unwrap();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert!(String::from_utf8_lossy(&body).contains("not ready yet"));
}

async fn mirrored_with_a_vault(fixture: &Fixture) -> (String, String) {
    let vault = fixture.drive.path().join("Vaults").join("ada");
    fs::create_dir_all(&vault).unwrap();
    fs::write(vault.join("secret.txt"), "private").unwrap();
    let mirrored = fixture.mirrored().await;
    fixture.settled(3).await;
    mirrored
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mirror_bucket_hides_the_vaults_folder() {
    let fixture = Fixture::new().await;
    let (bucket, _) = mirrored_with_a_vault(&fixture).await;
    assert_eq!(
        fixture.names_in(&bucket, "").await,
        vec!["Photos", "notes.txt"]
    );
    let folder = format!("/api/drives/{bucket}/items?path=vaults/ada");
    assert_eq!(
        fixture.send("GET", &folder, Value::Null).await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_in_the_vaults_of_a_mirror_cannot_be_read() {
    let fixture = Fixture::new().await;
    let (bucket, _) = mirrored_with_a_vault(&fixture).await;
    let file = format!("/api/drives/{bucket}/file?path=Vaults/ada/secret.txt");
    let text = format!("/api/drives/{bucket}/text?path=Vaults/ada/secret.txt");
    let answer = fixture.send("GET", &file, Value::Null).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert!(!String::from_utf8_lossy(&answer.body).contains("private"));
    assert_eq!(
        fixture.send("GET", &text, Value::Null).await.status,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_vaults_of_a_mirror_cannot_be_copied_to_a_drive() {
    let fixture = Fixture::new().await;
    let (bucket, _) = mirrored_with_a_vault(&fixture).await;
    let body = json!({"from": bucket, "paths": ["Vaults/ada/secret.txt"], "to": fixture.drive_id(), "folder": "Photos"});
    let answer = fixture.send("POST", "/api/copy", body).await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
    assert!(!fixture.drive.path().join("Photos/secret.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_mirror_still_backs_up_the_vaults() {
    let fixture = Fixture::new().await;
    let (bucket, id) = mirrored_with_a_vault(&fixture).await;
    let removed = fixture
        .send("DELETE", &format!("/api/mirrors/{id}"), Value::Null)
        .await;
    assert_eq!(removed.status, StatusCode::OK);
    assert!(
        fixture
            .names_in(&bucket, "")
            .await
            .contains(&String::from("Vaults"))
    );
}
