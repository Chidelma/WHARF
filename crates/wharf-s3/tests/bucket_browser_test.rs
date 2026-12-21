use std::fs;

use tempfile::TempDir;
use wharf_s3::{RemoteEntry, RemoteFile, RemoteStore};
use wharf_test_server::TestServer;

async fn filled(server: &TestServer) -> RemoteStore {
    let store = server.store("");
    let folder = TempDir::new().unwrap();
    let texts = [
        ("notes.txt", "hello world"),
        ("Photos/sun.jpg", "sun"),
        ("Photos/Beach/wave.jpg", "wave"),
        ("Music/song.mp3", "la"),
    ];
    for (key, text) in texts {
        let file = folder.path().join("upload");
        fs::write(&file, text).unwrap();
        store.upload_key(key, &file).await.unwrap();
    }
    store
}

fn names(entries: &[RemoteEntry]) -> Vec<(String, bool)> {
    let mut found: Vec<(String, bool)> = entries
        .iter()
        .map(|entry| (entry.name.clone(), entry.folder))
        .collect();
    found.sort();
    found
}

#[tokio::test(flavor = "multi_thread")]
async fn folder_lists_files_and_subfolders_at_the_top() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    let folder = browser.folder("", 100).await.unwrap();
    assert_eq!(
        names(&folder.entries),
        vec![
            (String::from("Music"), true),
            (String::from("Photos"), true),
            (String::from("notes.txt"), false)
        ]
    );
    assert!(!folder.truncated);
}

#[tokio::test(flavor = "multi_thread")]
async fn folder_lists_inside_a_folder() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    let folder = browser.folder("Photos", 100).await.unwrap();
    assert_eq!(
        names(&folder.entries),
        vec![
            (String::from("Beach"), true),
            (String::from("sun.jpg"), false)
        ]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn folder_gives_sizes_and_times_of_files() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    let folder = browser.folder("", 100).await.unwrap();
    let notes = folder
        .entries
        .iter()
        .find(|entry| entry.name == "notes.txt")
        .unwrap();
    assert_eq!(notes.size, 11);
    assert!(notes.modified_seconds.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn folder_stops_at_the_limit() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    let folder = browser.folder("", 2).await.unwrap();
    assert_eq!(folder.entries.len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn files_under_lists_every_file_below() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    let mut files = browser.files_under("Photos", 100).await.unwrap();
    files.sort_by(|left, right| left.key.cmp(&right.key));
    assert_eq!(
        files,
        vec![
            RemoteFile {
                key: String::from("Photos/Beach/wave.jpg"),
                size: 4
            },
            RemoteFile {
                key: String::from("Photos/sun.jpg"),
                size: 3
            }
        ]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn size_of_finds_a_file() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    assert_eq!(browser.size_of("notes.txt").await.unwrap(), Some(11));
}

#[tokio::test(flavor = "multi_thread")]
async fn size_of_a_missing_file_is_none() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    assert_eq!(browser.size_of("none.txt").await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn has_folder_sees_folders_only() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    assert!(browser.has_folder("Photos").await.unwrap());
    assert!(!browser.has_folder("Nothing").await.unwrap());
}

#[tokio::test(flavor = "multi_thread")]
async fn open_reads_a_range() {
    let server = TestServer::start().await;
    let browser = filled(&server).await.browser();
    let opened = browser
        .open("notes.txt", Some(String::from("bytes=6-10")))
        .await
        .unwrap();
    let bytes = opened.body.collect().await.unwrap().into_bytes();
    assert_eq!(&bytes[..], b"world");
    assert_eq!(opened.length, 5);
}

#[tokio::test(flavor = "multi_thread")]
async fn download_key_writes_the_file() {
    let server = TestServer::start().await;
    let store = filled(&server).await;
    let folder = TempDir::new().unwrap();
    let target = folder.path().join("sun.jpg");
    store.download_key("Photos/sun.jpg", &target).await.unwrap();
    assert_eq!(fs::read_to_string(target).unwrap(), "sun");
}
