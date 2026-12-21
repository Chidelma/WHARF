use std::fs;
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use sluice_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, ServerConfig, ServerOptions, ServerState,
    SharedDrive, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

fn drive() -> TempDir {
    let drive = TempDir::new().unwrap();
    fs::create_dir(drive.path().join("Photos")).unwrap();
    fs::create_dir(drive.path().join("archive")).unwrap();
    fs::write(drive.path().join("notes.txt"), "hello").unwrap();
    fs::write(drive.path().join("Budget.csv"), "1,2").unwrap();
    fs::write(drive.path().join(".hidden"), "").unwrap();
    fs::write(drive.path().join(".sluice-drive"), "id").unwrap();
    fs::write(drive.path().join("Photos").join("beach.jpg"), "jpg").unwrap();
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

async fn get(root: &Path, address: &str) -> (StatusCode, Value) {
    let request = Request::get(address)
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = router(root).oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn items(root: &Path, path: &str) -> (StatusCode, Value) {
    get(
        root,
        &format!("/api/drives/{}/items?path={path}", DriveKey::of(root)),
    )
    .await
}

#[tokio::test]
async fn top_folder_is_listed() {
    let drive = drive();
    let (status, _) = items(drive.path(), "").await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn folders_come_first_in_name_order() {
    let drive = drive();
    let (_, folder) = items(drive.path(), "").await;
    assert_eq!(folder["items"][0]["name"], "archive");
    assert_eq!(folder["items"][1]["name"], "Photos");
}

#[tokio::test]
async fn files_follow_in_name_order() {
    let drive = drive();
    let (_, folder) = items(drive.path(), "").await;
    assert_eq!(folder["items"][3]["name"], "Budget.csv");
}

#[tokio::test]
async fn sluice_files_are_not_listed() {
    let drive = drive();
    let (_, folder) = items(drive.path(), "").await;
    assert!(!folder.to_string().contains(".sluice-drive"));
}

#[tokio::test]
async fn dot_files_are_marked_hidden() {
    let drive = drive();
    let (_, folder) = items(drive.path(), "").await;
    assert_eq!(folder["items"][2]["hidden"], true);
}

#[tokio::test]
async fn file_size_is_given() {
    let drive = drive();
    let (_, folder) = items(drive.path(), "").await;
    assert_eq!(folder["items"][4]["size_bytes"], 5);
}

#[tokio::test]
async fn inner_folder_is_listed() {
    let drive = drive();
    let (_, folder) = items(drive.path(), "Photos").await;
    assert_eq!(folder["items"][0]["name"], "beach.jpg");
}

#[tokio::test]
async fn parent_steps_are_refused() {
    let drive = drive();
    let (status, _) = items(drive.path(), "Photos/..").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn missing_folder_is_not_found() {
    let drive = drive();
    let (status, _) = items(drive.path(), "Nothing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn file_cannot_be_listed() {
    let drive = drive();
    let (status, _) = items(drive.path(), "notes.txt").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn drive_that_is_not_shared_is_not_found() {
    let drive = drive();
    let (status, body) = get(drive.path(), "/api/drives/0123456789abcdef/items").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["message"], "this drive is not shared");
}

#[cfg(unix)]
#[tokio::test]
async fn link_out_of_the_drive_is_refused() {
    let drive = drive();
    let outside = TempDir::new().unwrap();
    std::os::unix::fs::symlink(outside.path(), drive.path().join("escape")).unwrap();
    let (status, _) = items(drive.path(), "escape").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn folder_can_be_watched() {
    let drive = drive();
    let address = format!(
        "/api/drives/{}/watch?path=Photos",
        DriveKey::of(drive.path())
    );
    let request = Request::get(address)
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = router(drive.path()).oneshot(request).await.unwrap();
    assert_eq!(response.headers()["content-type"], "text/event-stream");
}

#[tokio::test]
async fn change_in_a_watched_folder_is_sent() {
    let drive = drive();
    let address = format!(
        "/api/drives/{}/watch?path=Photos",
        DriveKey::of(drive.path())
    );
    let request = Request::get(address)
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = router(drive.path()).oneshot(request).await.unwrap();
    let mut body = response.into_body();
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    fs::write(drive.path().join("Photos").join("new.jpg"), "new").unwrap();
    let frame = tokio::time::timeout(std::time::Duration::from_secs(10), body.frame())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let text = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(text.contains("event: changed"));
    assert!(text.contains("\"path\":\"Photos\""));
}
