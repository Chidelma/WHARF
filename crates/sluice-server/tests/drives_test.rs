use std::path::PathBuf;

use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::Value;
use sluice_server::{
    DriveAccess, DriveCatalog, DriveKey, ServerConfig, ServerOptions, ServerState, SharedDrive,
    VolumeSource, WebApp,
};
use sluice_volumes::{Volume, VolumeKind, VolumeSpace};
use tower::ServiceExt;

fn volume(name: &str, path: &str, kind: VolumeKind, space: Option<VolumeSpace>) -> Volume {
    Volume {
        name: String::from(name),
        path: PathBuf::from(path),
        kind,
        space,
    }
}

fn volumes() -> Vec<Volume> {
    let space = VolumeSpace {
        total_bytes: 1000,
        free_bytes: 400,
    };
    vec![
        volume("Macintosh HD", "/", VolumeKind::Internal, Some(space)),
        volume(
            "Photos",
            "/Volumes/Photos",
            VolumeKind::External,
            Some(space),
        ),
        volume("HAVEN", "/Volumes/HAVEN", VolumeKind::Network, None),
    ]
}

fn config() -> ServerConfig {
    ServerConfig {
        listen: None,
        s3_listen: None,
        hosts: Vec::new(),
        admin_from: Vec::new(),
        people_from: None,
        shared_folder: None,
        vaults_folder: None,
        connected_buckets: Vec::new(),
        shared_drives: vec![SharedDrive {
            path: PathBuf::from("/Volumes/Photos"),
            bucket: String::from("photos"),
            access: DriveAccess::ReadWrite,
        }],
    }
}

async fn drives() -> Value {
    let options = ServerOptions {
        listen: "127.0.0.1:8080".parse().unwrap(),
        s3_listen: "127.0.0.1:9000".parse().unwrap(),
        web: PathBuf::from("."),
        hosts: Vec::new(),
        config: None,
    };
    let state = ServerState::new(DriveCatalog::new(config()), VolumeSource::fixed(volumes()));
    let request = Request::get("/api/drives")
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = WebApp::router(&options, state)
        .layer(axum::Extension(axum::extract::ConnectInfo(
            std::net::SocketAddr::from(([127, 0, 0, 1], 50000)),
        )))
        .oneshot(request)
        .await
        .unwrap();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn every_drive_is_listed() {
    assert_eq!(drives().await.as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn drive_name_is_given() {
    assert_eq!(drives().await[1]["name"], "Photos");
}

#[tokio::test]
async fn drive_kind_is_given() {
    assert_eq!(drives().await[2]["kind"], "network");
}

#[tokio::test]
async fn free_space_is_given() {
    assert_eq!(drives().await[0]["free_bytes"], 400);
}

#[tokio::test]
async fn the_mount_path_is_given() {
    assert_eq!(drives().await[2]["path"], "/Volumes/HAVEN");
}

#[tokio::test]
async fn unknown_space_is_null() {
    assert!(drives().await[2]["total_bytes"].is_null());
}

#[tokio::test]
async fn shared_drive_is_marked() {
    assert_eq!(drives().await[1]["shared"], true);
}

#[tokio::test]
async fn other_drives_are_not_shared() {
    assert_eq!(drives().await[0]["shared"], false);
}

#[tokio::test]
async fn bucket_name_is_not_shown() {
    assert!(!drives().await.to_string().contains("photos\""));
}

#[tokio::test]
async fn drive_id_comes_from_its_path() {
    assert_eq!(
        drives().await[1]["id"],
        DriveKey::of(std::path::Path::new("/Volumes/Photos"))
    );
}

#[test]
fn drive_id_is_short() {
    assert_eq!(DriveKey::of(std::path::Path::new("/")).len(), 16);
}

#[test]
fn different_paths_have_different_ids() {
    assert_ne!(
        DriveKey::of(std::path::Path::new("/a")),
        DriveKey::of(std::path::Path::new("/b"))
    );
}
