use std::fs;

use tempfile::TempDir;
use wharf_core::RelativePath;
use wharf_s3::{AccessKey, BucketState, RemoteSettings, RemoteStore, TransferSizes};
use wharf_test_server::TestServer;

fn path(text: &str) -> RelativePath {
    RelativePath::parse(text).unwrap()
}

async fn upload_text(store: &RemoteStore, name: &str, text: &str) -> wharf_core::RemoteObject {
    let folder = TempDir::new().unwrap();
    let file = folder.path().join("upload");
    fs::write(&file, text).unwrap();
    store.upload(&path(name), &file).await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_existing_bucket_is_ready() {
    let server = TestServer::start().await;
    assert_eq!(
        server.store("").bucket_state().await.unwrap(),
        BucketState::Ready
    );
}

fn store_for_bucket(server: &TestServer, bucket: &str) -> RemoteStore {
    let settings = RemoteSettings::new(&server.endpoint, "eu-west-2", bucket, "").unwrap();
    RemoteStore::connect(&settings, &TestServer::access_key())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bucket_that_does_not_exist_is_missing() {
    let server = TestServer::start().await;
    let store = store_for_bucket(&server, "not-there-yet");
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Missing);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_created_bucket_is_ready() {
    let server = TestServer::start().await;
    let store = store_for_bucket(&server, "made-by-wharf");
    store.create_bucket().await.unwrap();
    assert_eq!(store.bucket_state().await.unwrap(), BucketState::Ready);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_secret_cannot_check_the_bucket() {
    let server = TestServer::start().await;
    let store = server.store_with_key("", &AccessKey::new(TestServer::KEY_ID, "wrong-secret"));
    assert!(store.bucket_state().await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_secret_is_refused() {
    let server = TestServer::start().await;
    let store = server.store_with_key("", &AccessKey::new(TestServer::KEY_ID, "wrong-secret"));
    assert!(store.list().await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_empty_bucket_lists_nothing() {
    let server = TestServer::start().await;
    let listing = server.store("").list().await.unwrap();
    assert!(listing.objects.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_upload_shows_in_the_listing() {
    let server = TestServer::start().await;
    let store = server.store("");
    let uploaded = upload_text(&store, "notes/today.txt", "hello").await;
    let listing = store.list().await.unwrap();
    assert_eq!(
        listing.objects.get(&path("notes/today.txt")),
        Some(&uploaded)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_upload_reports_size_and_etag() {
    let server = TestServer::start().await;
    let uploaded = upload_text(&server.store(""), "a.txt", "hello").await;
    assert_eq!(uploaded.size, 5);
    assert!(!uploaded.etag.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prefix_keeps_objects_in_its_folder() {
    let server = TestServer::start().await;
    upload_text(&server.store("laptop"), "a.txt", "hello").await;
    let whole_bucket = server.store("").list().await.unwrap();
    assert!(whole_bucket.objects.contains_key(&path("laptop/a.txt")));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_prefix_lists_only_its_folder() {
    let server = TestServer::start().await;
    upload_text(&server.store("laptop"), "a.txt", "hello").await;
    upload_text(&server.store("phone"), "b.txt", "hello").await;
    let laptop = server.store("laptop/").list().await.unwrap();
    assert_eq!(
        laptop.objects.keys().collect::<Vec<_>>(),
        vec![&path("a.txt")]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn head_finds_an_object() {
    let server = TestServer::start().await;
    let store = server.store("");
    let uploaded = upload_text(&store, "a.txt", "hello").await;
    assert_eq!(store.head(&path("a.txt")).await.unwrap(), Some(uploaded));
}

#[tokio::test(flavor = "multi_thread")]
async fn head_of_a_missing_object_is_none() {
    let server = TestServer::start().await;
    assert_eq!(
        server.store("").head(&path("missing.txt")).await.unwrap(),
        None
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn delete_removes_the_object() {
    let server = TestServer::start().await;
    let store = server.store("");
    upload_text(&store, "a.txt", "hello").await;
    store.delete(&path("a.txt")).await.unwrap();
    assert_eq!(store.head(&path("a.txt")).await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_large_file_uploads_in_parts_and_reads_back_whole() {
    let server = TestServer::start().await;
    let sizes = TransferSizes {
        multipart_threshold: 5 * 1024 * 1024,
        part_size: 5 * 1024 * 1024,
    };
    let store = server.store("").with_sizes(sizes);
    let folder = TempDir::new().unwrap();
    let source = folder.path().join("large");
    let content: String = (0..11 * 1024 * 1024)
        .map(|index| char::from(b'a' + (index % 26) as u8))
        .collect();
    fs::write(&source, &content).unwrap();
    let uploaded = store.upload(&path("large.txt"), &source).await.unwrap();
    assert_eq!(uploaded.size, content.len() as u64);
    assert_eq!(
        store.read_text(&path("large.txt")).await.unwrap(),
        Some(content)
    );
}

#[tokio::test]
async fn copy_makes_a_second_object() {
    let server = TestServer::start().await;
    let store = server.store("");
    upload_text(&store, "a/b c.txt", "hello").await;
    store
        .copy(
            &path("a/b c.txt"),
            &path(".wharf-deleted/2026-12-17/a/b c.txt"),
        )
        .await
        .unwrap();
    assert!(store.head(&path("a/b c.txt")).await.unwrap().is_some());
    assert_eq!(
        store
            .head(&path(".wharf-deleted/2026-12-17/a/b c.txt"))
            .await
            .unwrap()
            .map(|object| object.size),
        Some(5)
    );
}

#[tokio::test]
async fn small_text_is_written_and_read_back() {
    let server = TestServer::start().await;
    let store = server.store("");
    store
        .put_text(&path(".wharf-drive"), "drive-1\n")
        .await
        .unwrap();
    assert_eq!(
        store.read_text(&path(".wharf-drive")).await.unwrap(),
        Some("drive-1\n".to_string())
    );
}

#[tokio::test]
async fn reading_missing_text_is_none() {
    let server = TestServer::start().await;
    let store = server.store("");
    assert_eq!(store.read_text(&path(".wharf-drive")).await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_download_writes_the_content() {
    let server = TestServer::start().await;
    let store = server.store("");
    let uploaded = upload_text(&store, "a.txt", "hello world").await;
    let folder = TempDir::new().unwrap();
    let destination = folder.path().join("copy");
    let downloaded = store.download(&path("a.txt"), &destination).await.unwrap();
    assert_eq!(fs::read_to_string(&destination).unwrap(), "hello world");
    assert_eq!(downloaded, uploaded);
}

#[tokio::test(flavor = "multi_thread")]
async fn downloading_a_missing_object_fails() {
    let server = TestServer::start().await;
    let folder = TempDir::new().unwrap();
    let result = server
        .store("")
        .download(&path("missing.txt"), &folder.path().join("copy"))
        .await;
    assert!(result.is_err());
}
