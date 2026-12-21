use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sluice_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, ServerConfig, ServerOptions, ServerState,
    SharedDrive, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

struct Answer {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

fn drive() -> TempDir {
    let drive = TempDir::new().unwrap();
    fs::create_dir_all(drive.path().join("Photos").join("Beach")).unwrap();
    fs::write(drive.path().join("Photos").join("a.jpg"), "aaa").unwrap();
    fs::write(
        drive.path().join("Photos").join("Beach").join("b.jpg"),
        "bb",
    )
    .unwrap();
    fs::create_dir(drive.path().join("Photos").join(".sluice-trash")).unwrap();
    fs::write(
        drive.path().join("Photos").join(".sluice-trash").join("x"),
        "x",
    )
    .unwrap();
    drive
}

fn router(root: &Path, access: DriveAccess) -> axum::Router {
    let options = ServerOptions {
        listen: "127.0.0.1:8080".parse().unwrap(),
        s3_listen: "127.0.0.1:9000".parse().unwrap(),
        web: PathBuf::from("."),
        hosts: Vec::new(),
        config: None,
    };
    let config = ServerConfig {
        listen: None,
        s3_listen: None,
        hosts: Vec::new(),
        admin_from: vec![sluice_accounts::AddressRange::parse("127.0.0.1").unwrap()],
        people_from: None,
        people: sluice_server::PeopleSetup::default(),
        connected_buckets: Vec::new(),
        shared_drives: vec![SharedDrive {
            path: root.to_path_buf(),
            access,
        }],
    };
    let state = ServerState::new(
        DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()])),
        VolumeSource::fixed(Vec::new()),
    );
    WebApp::router(&options, state).layer(axum::Extension(axum::extract::ConnectInfo(
        std::net::SocketAddr::from(([127, 0, 0, 1], 50000)),
    )))
}

async fn send(root: &Path, access: DriveAccess, method: &str, address: &str, body: Body) -> Answer {
    let request = Request::builder()
        .method(method)
        .uri(address)
        .header("host", "localhost:8080")
        .header("content-type", "application/json")
        .body(body)
        .unwrap();
    let response = router(root, access).oneshot(request).await.unwrap();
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

fn address(root: &Path, tail: &str) -> String {
    format!("/api/drives/{}/{tail}", DriveKey::of(root))
}

fn json_of(answer: &Answer) -> Value {
    serde_json::from_slice(&answer.body).unwrap_or(Value::Null)
}

fn hash_of(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn query(bytes: &[u8], extra: &str) -> String {
    format!(
        "uploads?path=Photos&name=new.txt&size={}&sha256={}{extra}",
        bytes.len(),
        hash_of(bytes)
    )
}

const WHOLE: &[u8] = b"helloworld";

async fn status(root: &Path, access: DriveAccess, bytes: &[u8], name: &str) -> Answer {
    let body =
        json!({"path": "Photos", "name": name, "size": bytes.len(), "sha256": hash_of(bytes)});
    send(
        root,
        access,
        "POST",
        &address(root, "uploads/check"),
        Body::from(body.to_string()),
    )
    .await
}

async fn put(root: &Path, bytes: &'static [u8], offset: u64, clash: &str) -> Answer {
    let tail = query(WHOLE, &format!("&offset={offset}&clash={clash}"));
    send(
        root,
        DriveAccess::ReadWrite,
        "PUT",
        &address(root, &tail),
        Body::from(bytes),
    )
    .await
}

#[tokio::test]
async fn new_upload_starts_at_zero() {
    let drive = drive();
    let answer = status(drive.path(), DriveAccess::ReadWrite, WHOLE, "new.txt").await;
    assert_eq!(json_of(&answer), json!({"offset": 0, "clash": false}));
}

#[tokio::test]
async fn status_tells_of_a_clash() {
    let drive = drive();
    let answer = status(drive.path(), DriveAccess::ReadWrite, b"aaa", "a.jpg").await;
    assert_eq!(json_of(&answer)["clash"], true);
}

#[tokio::test]
async fn whole_file_lands_in_place() {
    let drive = drive();
    let answer = put(drive.path(), WHOLE, 0, "ask").await;
    assert_eq!(json_of(&answer)["paths"][0], "new.txt");
    assert_eq!(
        fs::read(drive.path().join("Photos").join("new.txt")).unwrap(),
        WHOLE
    );
}

#[tokio::test]
async fn short_send_is_kept_for_later() {
    let drive = drive();
    let answer = put(drive.path(), b"hello", 0, "ask").await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    let state = status(drive.path(), DriveAccess::ReadWrite, WHOLE, "new.txt").await;
    assert_eq!(json_of(&state)["offset"], 5);
}

#[tokio::test]
async fn resend_from_the_start_finishes() {
    let drive = drive();
    put(drive.path(), b"hello", 0, "ask").await;
    let answer = put(drive.path(), WHOLE, 0, "ask").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(
        fs::read(drive.path().join("Photos").join("new.txt")).unwrap(),
        WHOLE
    );
}

#[tokio::test]
async fn send_of_the_rest_finishes() {
    let drive = drive();
    put(drive.path(), b"hello", 0, "ask").await;
    assert_eq!(
        put(drive.path(), b"world", 5, "ask").await.status,
        StatusCode::OK
    );
}

#[tokio::test]
async fn gap_gives_the_real_offset() {
    let drive = drive();
    let answer = put(drive.path(), b"world", 5, "ask").await;
    assert_eq!(answer.status, StatusCode::CONFLICT);
    assert_eq!(json_of(&answer)["offset"], 0);
}

#[tokio::test]
async fn wrong_bytes_are_refused() {
    let drive = drive();
    let answer = put(drive.path(), b"HELLOWORLD", 0, "ask").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(!drive.path().join("Photos").join("new.txt").exists());
}

#[tokio::test]
async fn upload_in_progress_is_not_listed() {
    let drive = drive();
    put(drive.path(), b"hello", 0, "ask").await;
    let answer = send(
        drive.path(),
        DriveAccess::ReadWrite,
        "GET",
        &address(drive.path(), "items?path=Photos"),
        Body::empty(),
    )
    .await;
    assert_eq!(json_of(&answer)["items"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn upload_shows_as_a_transfer() {
    let drive = drive();
    let app = router(drive.path(), DriveAccess::ReadWrite);
    let tail = query(WHOLE, "&offset=0");
    let request = Request::builder()
        .method("PUT")
        .uri(address(drive.path(), &tail))
        .header("host", "localhost:8080")
        .body(Body::from(WHOLE))
        .unwrap();
    app.clone().oneshot(request).await.unwrap();
    let request = Request::builder()
        .uri("/api/jobs")
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let body = app
        .oneshot(request)
        .await
        .unwrap()
        .into_body()
        .collect()
        .await
        .unwrap()
        .to_bytes();
    let jobs: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(jobs["jobs"][0]["title"], "Uploading new.txt");
    assert_eq!(jobs["jobs"][0]["done_bytes"], 10);
    assert_eq!(jobs["jobs"][0]["state"], "done");
}

#[tokio::test]
async fn read_only_drive_takes_no_uploads() {
    let drive = drive();
    let answer = status(drive.path(), DriveAccess::ReadOnly, WHOLE, "new.txt").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn big_upload_streams_through() {
    let drive = drive();
    let bytes: &'static [u8] = Box::leak(vec![7u8; 9_000_000].into_boxed_slice());
    let tail = format!(
        "uploads?path=Photos&name=big.bin&size={}&sha256={}",
        bytes.len(),
        hash_of(bytes)
    );
    let answer = send(
        drive.path(),
        DriveAccess::ReadWrite,
        "PUT",
        &address(drive.path(), &tail),
        Body::from(bytes),
    )
    .await;
    assert_eq!(json_of(&answer)["paths"][0], "big.bin");
    assert_eq!(
        fs::metadata(drive.path().join("Photos").join("big.bin"))
            .unwrap()
            .len(),
        9_000_000
    );
}

async fn zip(root: &Path, path: &str) -> Answer {
    let tail = format!("zip?path={path}");
    send(
        root,
        DriveAccess::ReadOnly,
        "GET",
        &address(root, &tail),
        Body::empty(),
    )
    .await
}

fn names_in(body: &[u8]) -> Vec<String> {
    let archive = zip::ZipArchive::new(Cursor::new(body.to_vec())).unwrap();
    archive
        .file_names()
        .map(|name| name.unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn folder_downloads_as_zip() {
    let drive = drive();
    let answer = zip(drive.path(), "Photos").await;
    assert_eq!(answer.headers["content-type"], "application/zip");
    assert_eq!(
        answer.headers["content-disposition"],
        "attachment; filename*=UTF-8''Photos.zip"
    );
}

#[tokio::test]
async fn zip_holds_every_file_and_folder() {
    let drive = drive();
    let mut names = names_in(&zip(drive.path(), "Photos").await.body);
    names.sort();
    assert_eq!(names, vec!["Beach/", "Beach/b.jpg", "a.jpg"]);
}

#[tokio::test]
async fn zip_files_keep_their_bytes() {
    let drive = drive();
    let body = zip(drive.path(), "Photos").await.body;
    let mut archive = zip::ZipArchive::new(Cursor::new(body)).unwrap();
    let mut text = String::new();
    archive
        .by_name("Beach/b.jpg")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, "bb");
}

#[tokio::test]
async fn whole_drive_zip_has_a_name() {
    let drive = drive();
    let answer = zip(drive.path(), "").await;
    assert_eq!(
        answer.headers["content-disposition"],
        "attachment; filename*=UTF-8''drive.zip"
    );
}

#[tokio::test]
async fn zip_of_a_file_is_refused() {
    let drive = drive();
    assert_eq!(
        zip(drive.path(), "Photos/a.jpg").await.status,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn zip_keeps_the_file_dates() {
    let drive = drive();
    let file = fs::File::options()
        .write(true)
        .open(drive.path().join("Photos").join("a.jpg"))
        .unwrap();
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_766_102_400))
        .unwrap();
    let body = zip(drive.path(), "Photos").await.body;
    let mut archive = zip::ZipArchive::new(Cursor::new(body)).unwrap();
    let date = archive.by_name("a.jpg").unwrap().last_modified().unwrap();
    assert_eq!((date.year(), date.month(), date.day()), (2025, 12, 19));
}

#[test]
fn zip_time_reads_a_leap_day() {
    let leap_day = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_709_208_000);
    let date = sluice_server::ZipTime::of(leap_day);
    assert_eq!(
        (date.year(), date.month(), date.day(), date.hour()),
        (2024, 2, 29, 12)
    );
}
