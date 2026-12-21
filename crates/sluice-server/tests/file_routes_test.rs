use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sluice_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, ServerConfig, ServerOptions, ServerState,
    SharedDrive, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

fn drive() -> TempDir {
    let drive = TempDir::new().unwrap();
    fs::create_dir_all(drive.path().join("Photos")).unwrap();
    fs::create_dir(drive.path().join("Backup")).unwrap();
    fs::write(drive.path().join("Photos").join("beach.jpg"), "jpg").unwrap();
    fs::write(drive.path().join("Backup").join("beach.jpg"), "old").unwrap();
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

async fn send(app: axum::Router, method: &str, address: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(address)
        .header("host", "localhost:8080")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn post(root: &Path, action: &str, body: Value) -> (StatusCode, Value) {
    let address = format!("/api/drives/{}/{action}", DriveKey::of(root));
    send(router(root, DriveAccess::ReadWrite), "POST", &address, body).await
}

async fn finished_job(app: axum::Router) -> Value {
    for _ in 0..600 {
        let (_, list) = send(app.clone(), "GET", "/api/jobs", Value::Null).await;
        if list["jobs"][0]["state"] != "running" {
            return list["jobs"][0].clone();
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    Value::Null
}

async fn transfer(root: &Path, body: Value) -> (StatusCode, Value) {
    let app = router(root, DriveAccess::ReadWrite);
    let address = format!("/api/drives/{}/transfer", DriveKey::of(root));
    let (status, _) = send(app.clone(), "POST", &address, body).await;
    (status, finished_job(app).await)
}

#[tokio::test]
async fn new_folder_is_made() {
    let drive = drive();
    post(
        drive.path(),
        "folders",
        json!({"path": "Photos", "name": "2027"}),
    )
    .await;
    assert!(drive.path().join("Photos/2027").is_dir());
}

#[tokio::test]
async fn new_folder_answers_its_path() {
    let drive = drive();
    let (_, body) = post(
        drive.path(),
        "folders",
        json!({"path": "Photos", "name": "2027"}),
    )
    .await;
    assert_eq!(body["paths"][0], "Photos/2027");
}

#[tokio::test]
async fn new_folder_with_a_taken_name_clashes() {
    let drive = drive();
    let (status, body) = post(
        drive.path(),
        "folders",
        json!({"path": "", "name": "Photos"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["clashes"][0], "Photos");
}

#[tokio::test]
async fn new_folder_with_a_slash_is_refused() {
    let drive = drive();
    let (status, _) = post(drive.path(), "folders", json!({"path": "", "name": "a/b"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn read_only_drive_refuses_changes() {
    let drive = drive();
    let address = format!("/api/drives/{}/folders", DriveKey::of(drive.path()));
    let app = router(drive.path(), DriveAccess::ReadOnly);
    let (status, _) = send(app, "POST", &address, json!({"path": "", "name": "New"})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn rename_changes_the_name() {
    let drive = drive();
    post(
        drive.path(),
        "rename",
        json!({"path": "Photos/beach.jpg", "name": "sea.jpg"}),
    )
    .await;
    assert!(drive.path().join("Photos/sea.jpg").exists());
}

#[tokio::test]
async fn rename_onto_a_taken_name_clashes() {
    let drive = drive();
    let (status, _) = post(
        drive.path(),
        "rename",
        json!({"path": "Photos", "name": "Backup"}),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn trash_takes_the_item_away() {
    let drive = drive();
    post(
        drive.path(),
        "trash",
        json!({"paths": ["Photos/beach.jpg"]}),
    )
    .await;
    assert!(!drive.path().join("Photos/beach.jpg").exists());
}

#[tokio::test]
async fn trashed_item_is_listed() {
    let drive = drive();
    post(
        drive.path(),
        "trash",
        json!({"paths": ["Photos/beach.jpg"]}),
    )
    .await;
    let address = format!("/api/drives/{}/trash", DriveKey::of(drive.path()));
    let (_, list) = send(
        router(drive.path(), DriveAccess::ReadWrite),
        "GET",
        &address,
        Value::Null,
    )
    .await;
    assert_eq!(list[0]["path"], "Photos/beach.jpg");
}

#[tokio::test]
async fn restore_brings_the_item_back() {
    let drive = drive();
    post(
        drive.path(),
        "trash",
        json!({"paths": ["Photos/beach.jpg"]}),
    )
    .await;
    let address = format!("/api/drives/{}/trash", DriveKey::of(drive.path()));
    let (_, list) = send(
        router(drive.path(), DriveAccess::ReadWrite),
        "GET",
        &address,
        Value::Null,
    )
    .await;
    post(drive.path(), "restore", json!({"ids": [list[0]["id"]]})).await;
    assert!(drive.path().join("Photos/beach.jpg").exists());
}

#[tokio::test]
async fn trash_of_the_drive_itself_is_refused() {
    let drive = drive();
    let (status, _) = post(drive.path(), "trash", json!({"paths": [""]})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn transfer_clash_is_answered_before_any_change() {
    let drive = drive();
    let body = json!({"action": "copy", "paths": ["Photos/beach.jpg"], "to": "Backup"});
    let (status, body) = post(drive.path(), "transfer", body).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["clashes"][0], "beach.jpg");
}

#[tokio::test]
async fn transfer_is_accepted_as_a_job() {
    let drive = drive();
    let body = json!({"action": "copy", "paths": ["Photos"], "to": "Backup"});
    let (status, _) = transfer(drive.path(), body).await;
    assert_eq!(status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn copy_job_finishes() {
    let drive = drive();
    let body = json!({"action": "copy", "paths": ["Photos"], "to": "Backup"});
    let (_, job) = transfer(drive.path(), body).await;
    assert_eq!(job["state"], "done");
    assert!(drive.path().join("Backup/Photos/beach.jpg").exists());
}

#[tokio::test]
async fn move_job_with_keep_both_renames() {
    let drive = drive();
    let body = json!({"action": "move", "paths": ["Photos/beach.jpg"], "to": "Backup", "clash": "keep_both"});
    transfer(drive.path(), body).await;
    assert!(drive.path().join("Backup/beach 2.jpg").exists());
}

#[tokio::test]
async fn job_has_a_plain_title() {
    let drive = drive();
    let body = json!({"action": "move", "paths": ["Photos"], "to": "Backup"});
    let (_, job) = transfer(drive.path(), body).await;
    assert_eq!(job["title"], "Moving Photos");
}

#[tokio::test]
async fn unknown_job_cannot_be_cancelled() {
    let drive = drive();
    let (status, _) = send(
        router(drive.path(), DriveAccess::ReadWrite),
        "DELETE",
        "/api/jobs/9",
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn jobs_can_be_watched() {
    let drive = drive();
    let request = Request::get("/api/jobs/watch")
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = router(drive.path(), DriveAccess::ReadWrite)
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.headers()["content-type"], "text/event-stream");
}

#[tokio::test]
async fn foreign_origin_cannot_change_files() {
    let drive = drive();
    let request = Request::post(format!(
        "/api/drives/{}/folders",
        DriveKey::of(drive.path())
    ))
    .header("host", "localhost:8080")
    .header("origin", "https://example.com")
    .header("content-type", "application/json")
    .body(Body::from(json!({"path": "", "name": "x"}).to_string()))
    .unwrap();
    let response = router(drive.path(), DriveAccess::ReadWrite)
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert!(!drive.path().join("x").exists());
}
