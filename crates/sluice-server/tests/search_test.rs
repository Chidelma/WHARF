use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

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
    let photos = drive.path().join("Photos");
    fs::create_dir_all(photos.join("Beach Trip")).unwrap();
    fs::write(photos.join("beach.JPG"), "aaaa").unwrap();
    fs::write(
        photos.join("Beach Trip").join("sunset beach.png"),
        "a".repeat(2_000),
    )
    .unwrap();
    fs::write(photos.join("Beach Trip").join("notes.txt"), "beach day").unwrap();
    fs::write(drive.path().join("beach plan.md"), "plan").unwrap();
    fs::write(drive.path().join(".beach-secret"), "hidden").unwrap();
    fs::create_dir(drive.path().join(".sluice-trash")).unwrap();
    fs::write(
        drive.path().join(".sluice-trash").join("old beach.jpg"),
        "x",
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

async fn search(root: &Path, query: &str) -> (StatusCode, Vec<(String, Value)>) {
    let address = format!("/api/drives/{}/search?{query}", DriveKey::of(root));
    let request = Request::builder()
        .uri(address)
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = router(root).oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, events_of(&String::from_utf8_lossy(&body)))
}

fn events_of(text: &str) -> Vec<(String, Value)> {
    text.split("\n\n")
        .filter_map(|block| {
            let name = block
                .lines()
                .find_map(|line| line.strip_prefix("event: "))?;
            let data = block
                .lines()
                .find_map(|line| line.strip_prefix("data: "))
                .unwrap_or("");
            Some((
                name.to_string(),
                serde_json::from_str(data).unwrap_or(Value::Null),
            ))
        })
        .collect()
}

async fn found(root: &Path, query: &str) -> Vec<String> {
    let mut names: Vec<String> = search(root, query)
        .await
        .1
        .iter()
        .filter(|(name, hit)| name == "found" && !hit["item"].is_null())
        .map(|(_, hit)| {
            format!(
                "{}|{}",
                hit["folder"].as_str().unwrap(),
                hit["item"]["name"].as_str().unwrap()
            )
        })
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn name_search_walks_every_folder() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "query=beach").await,
        vec![
            "Photos/Beach Trip|sunset beach.png",
            "Photos|Beach Trip",
            "Photos|beach.JPG",
            "|.beach-secret",
            "|beach plan.md"
        ]
    );
}

#[tokio::test]
async fn every_word_must_match() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "query=beach%20sun").await,
        vec!["Photos/Beach Trip|sunset beach.png"]
    );
}

#[tokio::test]
async fn search_starts_in_the_given_folder() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "path=Photos%2FBeach%20Trip&query=beach").await,
        vec!["Photos/Beach Trip|sunset beach.png"]
    );
}

#[tokio::test]
async fn trash_is_never_searched() {
    let drive = drive();
    assert!(
        !found(drive.path(), "query=old")
            .await
            .iter()
            .any(|name| name.contains("old beach"))
    );
}

#[tokio::test]
async fn folders_only() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "query=beach&kind=folder").await,
        vec!["Photos|Beach Trip"]
    );
}

#[tokio::test]
async fn extensions_filter_files() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "query=beach&extensions=jpg,png").await,
        vec!["Photos/Beach Trip|sunset beach.png", "Photos|beach.JPG"]
    );
}

#[tokio::test]
async fn size_filter_keeps_big_files() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "query=beach&min_bytes=1000").await,
        vec!["Photos/Beach Trip|sunset beach.png"]
    );
}

#[tokio::test]
async fn size_filter_keeps_small_files() {
    let drive = drive();
    assert_eq!(
        found(drive.path(), "query=beach&max_bytes=5&kind=file").await,
        vec!["Photos|beach.JPG", "|beach plan.md"]
    );
}

#[tokio::test]
async fn date_filter_keeps_new_files() {
    let drive = drive();
    let old = fs::File::options()
        .write(true)
        .open(drive.path().join("beach plan.md"))
        .unwrap();
    old.set_modified(UNIX_EPOCH + Duration::from_secs(1_000_000))
        .unwrap();
    let names = found(drive.path(), "query=plan&after=2000000").await;
    assert!(names.is_empty());
}

#[tokio::test]
async fn search_ends_with_done_and_end() {
    let drive = drive();
    let events = search(drive.path(), "query=beach").await.1;
    let last_found = events
        .iter()
        .rev()
        .find(|(name, _)| name == "found")
        .unwrap();
    assert_eq!(last_found.1["done"], true);
    assert_eq!(last_found.1["truncated"], false);
    assert_eq!(events.last().unwrap().0, "end");
}

#[tokio::test]
async fn hits_carry_their_query() {
    let drive = drive();
    let events = search(drive.path(), "query=Beach").await.1;
    assert_eq!(events[0].1["query"], "Beach");
}

#[tokio::test]
async fn empty_query_finds_nothing() {
    let drive = drive();
    let events = search(drive.path(), "query=").await.1;
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].1["done"], true);
}

#[tokio::test]
async fn unknown_folder_is_refused() {
    let drive = drive();
    assert_eq!(
        search(drive.path(), "path=Nowhere&query=a").await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn path_outside_the_drive_is_refused() {
    let drive = drive();
    assert_eq!(
        search(drive.path(), "path=..&query=a").await.0,
        StatusCode::BAD_REQUEST
    );
}

#[cfg(unix)]
#[tokio::test]
async fn links_are_not_followed() {
    let drive = drive();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("beach outside.txt"), "x").unwrap();
    std::os::unix::fs::symlink(outside.path(), drive.path().join("link")).unwrap();
    assert!(
        !found(drive.path(), "query=outside")
            .await
            .iter()
            .any(|name| name.contains("outside"))
    );
}

#[tokio::test]
async fn the_parts_of_a_sparse_bundle_are_not_searched() {
    let drive = drive();
    let bands = drive.path().join("Backup.sparsebundle").join("bands");
    fs::create_dir_all(&bands).unwrap();
    fs::write(bands.join("bandfile"), "1").unwrap();
    let hits = found(drive.path(), "query=band").await;
    assert!(hits.is_empty(), "{hits:?}");
}
