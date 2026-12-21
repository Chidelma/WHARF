use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use flate2::read::GzDecoder;
use http_body_util::BodyExt;
use serde_json::{Value, json};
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
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }

    fn header(&self, name: &str) -> &str {
        self.headers[name].to_str().unwrap()
    }
}

fn drive() -> TempDir {
    let drive = TempDir::new().unwrap();
    fs::create_dir(drive.path().join("Docs")).unwrap();
    fs::create_dir(drive.path().join("folder.zip")).unwrap();
    fs::write(drive.path().join("folder.zip").join("plain.txt"), "plain").unwrap();
    fs::write(drive.path().join("broken.zip"), "not a zip").unwrap();
    let file = File::create(drive.path().join("Docs").join("files.zip")).unwrap();
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();
    zip.start_file("notes.txt", options).unwrap();
    zip.write_all(b"hello world").unwrap();
    zip.start_file("empty.txt", options).unwrap();
    zip.start_file("2024/trip/photo.jpg", options).unwrap();
    zip.write_all(b"jpg").unwrap();
    zip.finish().unwrap();
    drive
}

fn image(name: &str) -> GzDecoder<File> {
    let images = Path::new(env!("CARGO_MANIFEST_DIR")).join("../wharf-disks/tests/images");
    GzDecoder::new(File::open(images.join(name)).unwrap())
}

fn disk_drive() -> TempDir {
    let drive = drive();
    let mut disk = File::create(drive.path().join("usb.img")).unwrap();
    std::io::copy(&mut image("fat.img.gz"), &mut disk).unwrap();
    tar::Archive::new(image("hfs.sparsebundle.tar.gz"))
        .unpack(drive.path())
        .unwrap();
    drive
}

async fn send(root: &Path, request: axum::http::request::Builder, body: Body) -> Answer {
    let options = ServerOptions {
        listen: "127.0.0.1:8080".parse().unwrap(),
        s3_listen: "127.0.0.1:9000".parse().unwrap(),
        web: PathBuf::from("."),
        hosts: Vec::new(),
        config: None,
    };
    let config = ServerConfig {
        shared_drives: vec![SharedDrive {
            path: root.to_path_buf(),
            access: DriveAccess::ReadWrite,
        }],
        admin_from: vec![wharf_accounts::AddressRange::parse("127.0.0.1").unwrap()],
        ..ServerConfig::default()
    };
    let state = ServerState::new(
        DriveCatalog::new(config, NetworkFolders::fixed(vec![std::env::temp_dir()])),
        VolumeSource::fixed(Vec::new()),
    );
    let response = WebApp::router(&options, state)
        .layer(axum::Extension(axum::extract::ConnectInfo(
            std::net::SocketAddr::from(([127, 0, 0, 1], 50000)),
        )))
        .oneshot(request.header("host", "localhost").body(body).unwrap())
        .await
        .unwrap();
    Answer {
        status: response.status(),
        headers: response.headers().clone(),
        body: response
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    }
}

async fn get(drive: &TempDir, action: &str, path: &str) -> Answer {
    let request = Request::get(address(drive, action, path));
    send(drive.path(), request, Body::empty()).await
}

fn address(drive: &TempDir, action: &str, path: &str) -> String {
    format!(
        "/api/drives/{}/{action}?path={path}",
        DriveKey::of(drive.path())
    )
}

fn names(view: &Value) -> Vec<&str> {
    view["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn a_zip_file_is_marked_as_one_that_opens() {
    let drive = drive();
    let view = get(&drive, "items", "Docs").await.json();
    assert_eq!(
        (&view["items"][0]["kind"], &view["items"][0]["opens"]),
        (&json!("file"), &json!(true))
    );
}

#[tokio::test]
async fn a_zip_file_lists_like_a_read_only_folder() {
    let drive = drive();
    let view = get(&drive, "items", "Docs/files.zip").await.json();
    assert_eq!(names(&view), ["2024", "empty.txt", "notes.txt"]);
    assert_eq!(view["read_only"], true);
}

#[tokio::test]
async fn a_zip_file_is_marked_as_an_archive() {
    let drive = drive();
    let view = get(&drive, "items", "Docs/files.zip").await.json();
    assert_eq!(view["archive"], true);
}

#[tokio::test]
async fn a_plain_folder_is_not_marked_as_an_archive() {
    let drive = drive();
    let view = get(&drive, "items", "Docs").await.json();
    assert_eq!(view["archive"], false);
}

#[tokio::test]
async fn a_folder_inside_a_zip_file_lists() {
    let drive = drive();
    let view = get(&drive, "items", "Docs/files.zip/2024/trip")
        .await
        .json();
    assert_eq!(names(&view), ["photo.jpg"]);
    assert_eq!(view["path"], "Docs/files.zip/2024/trip");
}

#[tokio::test]
async fn a_real_folder_named_like_a_zip_file_stays_a_folder() {
    let drive = drive();
    let view = get(&drive, "items", "folder.zip").await.json();
    assert_eq!(names(&view), ["plain.txt"]);
    assert_eq!(view["read_only"], false);
}

#[tokio::test]
async fn a_file_inside_is_served() {
    let drive = drive();
    let answer = get(&drive, "file", "Docs/files.zip/2024/trip/photo.jpg").await;
    assert_eq!(answer.body, b"jpg");
    assert_eq!(answer.header("content-type"), "image/jpeg");
    assert_eq!(answer.header("content-length"), "3");
    assert!(answer.header("content-security-policy").contains("sandbox"));
}

#[tokio::test]
async fn a_part_of_a_file_inside_is_served() {
    let drive = drive();
    let request = Request::get(address(&drive, "file", "Docs/files.zip/notes.txt"))
        .header("range", "bytes=6-10");
    let answer = send(drive.path(), request, Body::empty()).await;
    assert_eq!(answer.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(answer.header("content-range"), "bytes 6-10/11");
    assert_eq!(answer.body, b"world");
}

#[tokio::test]
async fn an_empty_file_inside_is_served() {
    let drive = drive();
    let answer = get(&drive, "file", "Docs/files.zip/empty.txt").await;
    assert_eq!((answer.status, answer.body.len()), (StatusCode::OK, 0));
}

#[tokio::test]
async fn the_zip_file_itself_still_downloads() {
    let drive = drive();
    let answer = get(&drive, "file", "Docs/files.zip").await;
    assert_eq!(
        answer.body,
        fs::read(drive.path().join("Docs").join("files.zip")).unwrap()
    );
}

#[tokio::test]
async fn text_inside_is_read() {
    let drive = drive();
    let view = get(&drive, "text", "Docs/files.zip/notes.txt").await.json();
    assert_eq!(view["text"], "hello world");
}

#[tokio::test]
async fn a_folder_inside_downloads_as_zip() {
    let drive = drive();
    let answer = get(&drive, "zip", "Docs/files.zip/2024").await;
    let mut zip = ZipArchive::new(Cursor::new(answer.body)).unwrap();
    let mut text = String::new();
    zip.by_name("trip/photo.jpg")
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    assert_eq!(text, "jpg");
}

#[tokio::test]
async fn a_missing_item_inside_is_not_found() {
    let drive = drive();
    let answer = get(&drive, "file", "Docs/files.zip/gone.txt").await;
    assert_eq!(answer.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_path_that_leads_out_of_a_zip_file_is_refused() {
    let drive = drive();
    let answer = get(&drive, "file", "Docs/files.zip/../../broken.zip").await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_damaged_zip_file_says_so() {
    let drive = drive();
    let answer = get(&drive, "items", "broken.zip").await;
    assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
}

async fn post(drive: &TempDir, action: &str, body: Value) -> StatusCode {
    let request = Request::post(format!(
        "/api/drives/{}/{action}",
        DriveKey::of(drive.path())
    ))
    .header("content-type", "application/json");
    send(drive.path(), request, Body::from(body.to_string()))
        .await
        .status
}

async fn transfer(drive: &TempDir, action: &str, path: &str) -> StatusCode {
    let request = Request::post(format!(
        "/api/drives/{}/transfer",
        DriveKey::of(drive.path())
    ))
    .header("content-type", "application/json");
    let body = json!({ "action": action, "paths": [path], "to": "Docs" }).to_string();
    send(drive.path(), request, Body::from(body)).await.status
}

fn waited_text(path: &Path) -> Option<String> {
    (0..100).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(50));
        fs::read_to_string(path).ok()
    })
}

#[tokio::test]
async fn a_folder_inside_copies_out() {
    let drive = drive();
    let status = transfer(&drive, "copy", "Docs/files.zip/2024").await;
    let copied = drive.path().join("Docs/2024/trip/photo.jpg");
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(waited_text(&copied).as_deref(), Some("jpg"));
}

#[tokio::test]
async fn nothing_moves_out_of_a_zip_file() {
    let drive = drive();
    let status = transfer(&drive, "move", "Docs/files.zip/notes.txt").await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_missing_item_does_not_copy_out() {
    let drive = drive();
    let status = transfer(&drive, "copy", "Docs/files.zip/gone.txt").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_new_folder_inside_a_zip_file_is_refused() {
    let drive = drive();
    let request = Request::post(format!(
        "/api/drives/{}/folders",
        DriveKey::of(drive.path())
    ))
    .header("content-type", "application/json");
    let body = json!({ "path": "Docs/files.zip", "name": "New" }).to_string();
    let answer = send(drive.path(), request, Body::from(body)).await;
    assert!(answer.status.is_client_error());
}

#[tokio::test]
async fn files_inside_do_not_go_straight_to_a_bucket() {
    let drive = drive();
    let request = Request::post("/api/copy").header("content-type", "application/json");
    let body = json!({
        "from": DriveKey::of(drive.path()),
        "paths": ["Docs/files.zip/notes.txt"],
        "to": "bucket-photos",
    });
    let answer = send(drive.path(), request, Body::from(body.to_string())).await;
    let message = answer.json()["message"].to_string();
    assert!(message.contains("inside a compressed file"), "{message}");
}

#[tokio::test]
async fn a_disk_image_is_marked_as_one_that_opens() {
    let drive = disk_drive();
    let view = get(&drive, "items", "").await.json();
    let last = view["items"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        (&last["name"], &last["opens"]),
        (&json!("usb.img"), &json!(true))
    );
}

#[tokio::test]
async fn a_disk_image_lists_like_a_read_only_folder() {
    let drive = disk_drive();
    let view = get(&drive, "items", "usb.img").await.json();
    assert_eq!(
        names(&view),
        ["2024", "empty.txt", "lines.txt", "notes.txt"]
    );
    assert_eq!(view["read_only"], true);
}

#[tokio::test]
async fn a_file_inside_a_disk_image_is_served() {
    let drive = disk_drive();
    let answer = get(&drive, "file", "usb.img/2024/trip/photo.jpg").await;
    assert_eq!(answer.body, b"photo bytes");
}

#[tokio::test]
async fn a_sparse_bundle_lists_like_a_read_only_folder() {
    let drive = disk_drive();
    let view = get(&drive, "items", "hfs.sparsebundle").await.json();
    assert_eq!(
        names(&view),
        ["2024", "empty.txt", "lines.txt", "notes.txt"]
    );
    assert_eq!(view["read_only"], true);
}

#[tokio::test]
async fn a_folder_inside_a_sparse_bundle_copies_out() {
    let drive = disk_drive();
    let status = transfer(&drive, "copy", "hfs.sparsebundle/2024").await;
    let copied = drive.path().join("Docs/2024/trip/photo.jpg");
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(waited_text(&copied).as_deref(), Some("photo bytes"));
}

#[tokio::test]
async fn a_whole_sparse_bundle_downloads_as_it_is_stored() {
    let drive = disk_drive();
    let answer = get(&drive, "zip", "hfs.sparsebundle").await;
    let zip = ZipArchive::new(Cursor::new(answer.body)).unwrap();
    assert!(
        zip.file_names()
            .any(|name| name.unwrap().ends_with("bands/0"))
    );
}

#[tokio::test]
async fn nothing_is_written_inside_a_sparse_bundle() {
    let drive = disk_drive();
    let folder = json!({ "path": "hfs.sparsebundle", "name": "New" });
    let rename = json!({ "path": "hfs.sparsebundle/bands/0", "name": "1" });
    let trash = json!({ "paths": ["hfs.sparsebundle/token"] });
    assert_eq!(post(&drive, "folders", folder).await, StatusCode::FORBIDDEN);
    assert_eq!(post(&drive, "rename", rename).await, StatusCode::FORBIDDEN);
    assert_eq!(post(&drive, "trash", trash).await, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_whole_sparse_bundle_can_be_renamed() {
    let drive = disk_drive();
    let rename = json!({ "path": "hfs.sparsebundle", "name": "old.sparsebundle" });
    assert_eq!(post(&drive, "rename", rename).await, StatusCode::OK);
    assert!(drive.path().join("old.sparsebundle/bands/0").is_file());
}
