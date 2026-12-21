use std::fs;
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use sluice_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, ServerConfig, ServerOptions, ServerState,
    SharedDrive, TextReader, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

fn drive() -> TempDir {
    let drive = TempDir::new().unwrap();
    fs::create_dir(drive.path().join("Photos")).unwrap();
    fs::create_dir(drive.path().join(".sluice-trash")).unwrap();
    fs::write(drive.path().join(".sluice-trash").join("items.jsonl"), "{}").unwrap();
    fs::write(drive.path().join("notes.txt"), "hello world").unwrap();
    fs::write(drive.path().join("report.pdf"), "%PDF-1.4").unwrap();
    fs::write(drive.path().join("page.html"), "<script>alert(1)</script>").unwrap();
    fs::write(drive.path().join("my photo.jpg"), "jpg").unwrap();
    fs::write(
        drive.path().join("big.log"),
        vec![b'a'; TextReader::LIMIT_BYTES as usize + 10],
    )
    .unwrap();
    drive
}

fn router(root: &Path) -> axum::Router {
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
            access: DriveAccess::ReadOnly,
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

async fn send(root: &Path, address: &str, range: Option<&str>) -> Answer {
    let mut request = Request::get(address).header("host", "localhost:8080");
    if let Some(range) = range {
        request = request.header("range", range);
    }
    let response = router(root)
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    Answer {
        status,
        headers,
        body: body.to_vec(),
    }
}

async fn file(root: &Path, query: &str) -> Answer {
    let address = format!("/api/drives/{}/file?{query}", DriveKey::of(root));
    send(root, &address, None).await
}

async fn text(root: &Path, path: &str) -> (StatusCode, Value) {
    let address = format!("/api/drives/{}/text?path={path}", DriveKey::of(root));
    let answer = send(root, &address, None).await;
    let body = serde_json::from_slice(&answer.body).unwrap_or(Value::Null);
    (answer.status, body)
}

fn header(answer: &Answer, name: &str) -> String {
    answer
        .headers
        .get(name)
        .map(|value| value.to_str().unwrap().to_string())
        .unwrap_or_default()
}

#[tokio::test]
async fn file_is_served() {
    let drive = drive();
    let answer = file(drive.path(), "path=notes.txt").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(answer.body, b"hello world");
}

#[tokio::test]
async fn file_has_its_content_type() {
    let drive = drive();
    let answer = file(drive.path(), "path=report.pdf").await;
    assert_eq!(header(&answer, "content-type"), "application/pdf");
}

#[tokio::test]
async fn range_gives_part_of_the_file() {
    let drive = drive();
    let address = format!(
        "/api/drives/{}/file?path=notes.txt",
        DriveKey::of(drive.path())
    );
    let answer = send(drive.path(), &address, Some("bytes=6-10")).await;
    assert_eq!(answer.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(answer.body, b"world");
}

#[tokio::test]
async fn file_opens_inline_by_default() {
    let drive = drive();
    let answer = file(drive.path(), "path=my%20photo.jpg").await;
    assert_eq!(
        header(&answer, "content-disposition"),
        "inline; filename*=UTF-8''my%20photo.jpg"
    );
}

#[tokio::test]
async fn download_asks_to_save() {
    let drive = drive();
    let answer = file(drive.path(), "path=notes.txt&download=true").await;
    assert!(header(&answer, "content-disposition").starts_with("attachment;"));
}

#[tokio::test]
async fn web_page_files_run_in_a_sandbox() {
    let drive = drive();
    let answer = file(drive.path(), "path=page.html").await;
    assert!(header(&answer, "content-security-policy").starts_with("sandbox"));
}

#[tokio::test]
async fn pdf_files_can_use_the_browser_viewer() {
    let drive = drive();
    let answer = file(drive.path(), "path=report.pdf").await;
    assert_eq!(header(&answer, "content-security-policy"), "");
}

#[tokio::test]
async fn files_may_show_inside_the_page() {
    let drive = drive();
    let answer = file(drive.path(), "path=report.pdf").await;
    assert_eq!(header(&answer, "x-frame-options"), "SAMEORIGIN");
}

#[tokio::test]
async fn other_answers_may_not_show_inside_a_page() {
    let drive = drive();
    let address = format!(
        "/api/drives/{}/text?path=notes.txt",
        DriveKey::of(drive.path())
    );
    let answer = send(drive.path(), &address, None).await;
    assert_eq!(header(&answer, "x-frame-options"), "DENY");
}

#[tokio::test]
async fn folder_is_not_a_file() {
    let drive = drive();
    let answer = file(drive.path(), "path=Photos").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn trash_files_are_not_served() {
    let drive = drive();
    let answer = file(drive.path(), "path=.sluice-trash/items.jsonl").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn path_cannot_leave_the_drive() {
    let drive = drive();
    let answer = file(drive.path(), "path=../etc/passwd").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn missing_file_is_not_found() {
    let drive = drive();
    let answer = file(drive.path(), "path=gone.txt").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unshared_drive_has_no_files() {
    let drive = drive();
    let answer = send(
        drive.path(),
        "/api/drives/0000000000000000/file?path=notes.txt",
        None,
    )
    .await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn text_is_read() {
    let drive = drive();
    let (_, view) = text(drive.path(), "notes.txt").await;
    assert_eq!(view["text"], "hello world");
    assert_eq!(view["truncated"], false);
}

#[tokio::test]
async fn long_text_is_cut() {
    let drive = drive();
    let (_, view) = text(drive.path(), "big.log").await;
    assert_eq!(view["truncated"], true);
    assert_eq!(
        view["text"].as_str().unwrap().len(),
        TextReader::LIMIT_BYTES as usize
    );
}

#[cfg(unix)]
#[tokio::test]
async fn link_out_of_the_drive_is_refused() {
    let drive = drive();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("secret.txt"), "secret").unwrap();
    std::os::unix::fs::symlink(
        outside.path().join("secret.txt"),
        drive.path().join("link.txt"),
    )
    .unwrap();
    let answer = file(drive.path(), "path=link.txt").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}
