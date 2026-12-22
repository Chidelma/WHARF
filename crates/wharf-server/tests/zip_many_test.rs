use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use tempfile::TempDir;
use tower::ServiceExt;
use wharf_server::{
    DriveAccess, DriveCatalog, DriveKey, NetworkFolders, ServerConfig, ServerOptions, ServerState,
    SharedDrive, VolumeSource, WebApp,
};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

struct Answer {
    status: StatusCode,
    disposition: String,
    body: Vec<u8>,
}

impl Answer {
    fn names(&self) -> Vec<String> {
        let mut zip = ZipArchive::new(Cursor::new(self.body.clone())).unwrap();
        let mut names: Vec<String> = (0..zip.len())
            .map(|index| zip.by_index(index).unwrap().name().unwrap().to_string())
            .collect();
        names.sort();
        names
    }

    fn text_of(&self, name: &str) -> String {
        let mut zip = ZipArchive::new(Cursor::new(self.body.clone())).unwrap();
        let mut text = String::new();
        zip.by_name(name)
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        text
    }
}

fn drive() -> TempDir {
    let drive = TempDir::new().unwrap();
    fs::create_dir_all(drive.path().join("Photos/2024")).unwrap();
    fs::write(drive.path().join("Photos/beach.jpg"), "jpg").unwrap();
    fs::write(drive.path().join("Photos/2024/trip.jpg"), "trip").unwrap();
    fs::write(drive.path().join("Photos/.wharf-drive"), "id").unwrap();
    fs::write(drive.path().join("notes.txt"), "hello").unwrap();
    fs::write(drive.path().join("budget.csv"), "1,2").unwrap();
    fs::write(drive.path().join(".wharf-drive"), "id").unwrap();
    let file = File::create(drive.path().join("files.zip")).unwrap();
    let mut zip = ZipWriter::new(file);
    zip.start_file("inner.txt", SimpleFileOptions::default())
        .unwrap();
    zip.write_all(b"inner").unwrap();
    zip.finish().unwrap();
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
        admin_from: vec![wharf_accounts::AddressRange::parse("127.0.0.1").unwrap()],
        shared_drives: vec![SharedDrive {
            path: root.to_path_buf(),
            access: DriveAccess::ReadOnly,
        }],
        ..ServerConfig::default()
    };
    let state = ServerState::new(
        DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()])),
        VolumeSource::fixed(Vec::new()),
    );
    WebApp::router(&options, state).layer(axum::Extension(axum::extract::ConnectInfo(
        std::net::SocketAddr::from(([127, 0, 0, 1], 50000)),
    )))
}

async fn zip(root: &Path, path: &str, names: &str) -> Answer {
    let address = format!("/api/drives/{}/zip", DriveKey::of(root));
    let request = Request::post(address)
        .header("host", "localhost:8080")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(format!("path={path}&names={names}")))
        .unwrap();
    let response = router(root).oneshot(request).await.unwrap();
    let status = response.status();
    let disposition = response
        .headers()
        .get("content-disposition")
        .map(|value| value.to_str().unwrap().to_string())
        .unwrap_or_default();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    Answer {
        status,
        disposition,
        body: body.to_vec(),
    }
}

#[tokio::test]
async fn chosen_files_and_folders_come_in_one_zip() {
    let drive = drive();
    let answer = zip(drive.path(), "", "notes.txt%2FPhotos").await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(
        answer.names(),
        vec![
            "Photos/",
            "Photos/2024/",
            "Photos/2024/trip.jpg",
            "Photos/beach.jpg",
            "notes.txt"
        ]
    );
    assert_eq!(answer.text_of("Photos/2024/trip.jpg"), "trip");
}

#[tokio::test]
async fn items_that_were_not_chosen_stay_out() {
    let drive = drive();
    let answer = zip(drive.path(), "", "notes.txt").await;
    assert_eq!(answer.names(), vec!["notes.txt"]);
}

#[tokio::test]
async fn items_in_a_folder_keep_only_their_own_names() {
    let drive = drive();
    let answer = zip(drive.path(), "Photos", "beach.jpg%2F2024").await;
    assert_eq!(answer.names(), vec!["2024/", "2024/trip.jpg", "beach.jpg"]);
}

#[tokio::test]
async fn the_zip_is_named_after_the_folder() {
    let drive = drive();
    let answer = zip(drive.path(), "Photos", "beach.jpg").await;
    assert!(
        answer.disposition.contains("Photos.zip"),
        "{}",
        answer.disposition
    );
}

#[tokio::test]
async fn a_name_chosen_twice_comes_once() {
    let drive = drive();
    let answer = zip(drive.path(), "", "notes.txt%2Fnotes.txt").await;
    assert_eq!(answer.names(), vec!["notes.txt"]);
}

#[tokio::test]
async fn wharf_files_are_left_out() {
    let drive = drive();
    let answer = zip(drive.path(), "", ".wharf-drive%2Fnotes.txt").await;
    assert_eq!(answer.names(), vec!["notes.txt"]);
}

#[tokio::test]
async fn a_parent_step_is_refused() {
    let drive = drive();
    let answer = zip(drive.path(), "Photos", "..").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn no_names_are_refused() {
    let drive = drive();
    let answer = zip(drive.path(), "", "%2F").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_missing_item_is_not_found() {
    let drive = drive();
    let answer = zip(drive.path(), "", "notes.txt%2Fgone.txt").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_zip_file_comes_as_a_file() {
    let drive = drive();
    let answer = zip(drive.path(), "", "files.zip").await;
    assert_eq!(answer.names(), vec!["files.zip"]);
}

#[tokio::test]
async fn items_inside_an_archive_are_refused() {
    let drive = drive();
    let answer = zip(drive.path(), "files.zip", "inner.txt").await;
    assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn too_many_names_are_refused() {
    let drive = drive();
    let names: Vec<String> = (0..10_001).map(|number| format!("f{number}")).collect();
    let answer = zip(drive.path(), "", &names.join("%2F")).await;
    assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn one_folder_still_downloads_with_a_plain_link() {
    let drive = drive();
    let address = format!("/api/drives/{}/zip?path=Photos", DriveKey::of(drive.path()));
    let request = Request::get(address)
        .header("host", "localhost:8080")
        .body(Body::empty())
        .unwrap();
    let response = router(drive.path()).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_post_from_another_site_is_refused() {
    let drive = drive();
    let address = format!("/api/drives/{}/zip", DriveKey::of(drive.path()));
    let request = Request::post(address)
        .header("host", "localhost:8080")
        .header("origin", "https://other.example")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("path=&names=notes.txt"))
        .unwrap();
    let response = router(drive.path()).oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

async fn form_post(root: &Path, origin: &str, fetch_site: &str) -> StatusCode {
    let address = format!("/api/drives/{}/zip", DriveKey::of(root));
    let request = Request::post(address)
        .header("host", "localhost:8080")
        .header("origin", origin)
        .header("sec-fetch-site", fetch_site)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from("path=&names=notes.txt"))
        .unwrap();
    router(root).oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn a_form_on_the_own_page_downloads() {
    let drive = drive();
    assert_eq!(
        form_post(drive.path(), "null", "same-origin").await,
        StatusCode::OK
    );
}

#[tokio::test]
async fn a_hidden_form_from_another_site_is_refused() {
    let drive = drive();
    assert_eq!(
        form_post(drive.path(), "null", "cross-site").await,
        StatusCode::FORBIDDEN
    );
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_out_of_the_drive_is_refused() {
    let drive = drive();
    let outside = TempDir::new().unwrap();
    fs::write(outside.path().join("secret.txt"), "secret").unwrap();
    std::os::unix::fs::symlink(outside.path(), drive.path().join("away")).unwrap();
    let answer = zip(drive.path(), "", "notes.txt%2Faway").await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}
