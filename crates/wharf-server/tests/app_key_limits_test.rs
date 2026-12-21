mod app_server;

use std::net::SocketAddr;
use std::sync::Arc;

use app_server::AppServer;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::error::ProvideErrorMetadata;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart, Delete, ObjectIdentifier};
use tokio::net::TcpListener;
use wharf_accounts::KeyLimit;
use wharf_server::{DriveAccess, S3App, ServerState};

const BUCKET: &str = "tachyon";
const DENIED: &str = "AccessDenied";

struct Fixture {
    server: AppServer,
    state: Arc<ServerState>,
    address: SocketAddr,
}

impl Fixture {
    async fn new() -> Self {
        let server = AppServer::new(BUCKET, DriveAccess::ReadWrite);
        let state = server.state(true);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = S3App::router(state.clone());
        let app = app.into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self {
            server,
            state,
            address,
        }
    }

    fn client(&self, access: &str, secret: &str) -> Client {
        let keys = Credentials::new(access, secret, None, None, "tests");
        let config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new("us-east-1"))
            .credentials_provider(keys)
            .endpoint_url(format!("http://{}", self.address))
            .force_path_style(true)
            .build();
        Client::from_conf(config)
    }

    fn main_client(&self) -> Client {
        self.client(AppServer::ACCESS_KEY, AppServer::SECRET_KEY)
    }

    fn limited(&self, name: &str, prefix: &str, read_only: bool) -> Client {
        let limit = KeyLimit {
            prefix: String::from(prefix),
            read_only,
        };
        let store = self.state.apps().store();
        let key = store.add_key(BUCKET, name, limit).unwrap();
        self.client(&key.access_key, &key.secret_key)
    }

    async fn put_with(client: &Client, key: &str) -> Option<String> {
        let body = ByteStream::from_static(b"note");
        let put = client.put_object().bucket(BUCKET).key(key).body(body);
        put.send()
            .await
            .err()
            .and_then(|error| error.code().map(String::from))
    }

    async fn text_with(client: &Client, key: &str) -> Result<String, String> {
        let answer = client.get_object().bucket(BUCKET).key(key).send().await;
        let answer = answer.map_err(|error| error.code().unwrap_or_default().to_string())?;
        let bytes = answer.body.collect().await.unwrap().to_vec();
        Ok(String::from_utf8(bytes).unwrap())
    }

    async fn list_code(client: &Client, prefix: &str) -> Option<String> {
        let list = client.list_objects_v2().bucket(BUCKET).prefix(prefix);
        list.send()
            .await
            .err()
            .and_then(|error| error.code().map(String::from))
    }
}

#[tokio::test]
async fn a_part_key_writes_and_reads_inside_its_folder() {
    let fixture = Fixture::new().await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    assert_eq!(Fixture::put_with(&staging, "staging/a.txt").await, None);
    assert_eq!(
        Fixture::text_with(&staging, "staging/a.txt").await.unwrap(),
        "note"
    );
}

#[tokio::test]
async fn a_part_key_cannot_write_outside_its_folder() {
    let fixture = Fixture::new().await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    let code = Fixture::put_with(&staging, "production/a.txt").await;
    assert_eq!(code.as_deref(), Some(DENIED));
}

#[tokio::test]
async fn a_part_key_cannot_read_outside_its_folder() {
    let fixture = Fixture::new().await;
    Fixture::put_with(&fixture.main_client(), "production/a.txt").await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    let read = Fixture::text_with(&staging, "production/a.txt").await;
    assert_eq!(read.unwrap_err(), DENIED);
}

#[tokio::test]
async fn a_part_key_lists_only_inside_its_folder() {
    let fixture = Fixture::new().await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    assert_eq!(Fixture::list_code(&staging, "staging/").await, None);
    assert_eq!(
        Fixture::list_code(&staging, "").await.as_deref(),
        Some(DENIED)
    );
    assert_eq!(
        Fixture::list_code(&staging, "production/").await.as_deref(),
        Some(DENIED)
    );
}

#[tokio::test]
async fn a_reader_reads_and_lists_its_folder() {
    let fixture = Fixture::new().await;
    Fixture::put_with(&fixture.main_client(), "tfstate/one/state").await;
    let reader = fixture.limited("backup", "tfstate/one/", true);
    assert_eq!(
        Fixture::text_with(&reader, "tfstate/one/state")
            .await
            .unwrap(),
        "note"
    );
    assert_eq!(Fixture::list_code(&reader, "tfstate/one/").await, None);
}

#[tokio::test]
async fn a_reader_cannot_write() {
    let fixture = Fixture::new().await;
    let reader = fixture.limited("backup", "tfstate/one/", true);
    let code = Fixture::put_with(&reader, "tfstate/one/new").await;
    assert_eq!(code.as_deref(), Some(DENIED));
}

#[tokio::test]
async fn a_reader_cannot_delete() {
    let fixture = Fixture::new().await;
    Fixture::put_with(&fixture.main_client(), "tfstate/one/state").await;
    let reader = fixture.limited("backup", "tfstate/one/", true);
    let delete = reader
        .delete_object()
        .bucket(BUCKET)
        .key("tfstate/one/state");
    assert_eq!(delete.send().await.unwrap_err().code(), Some(DENIED));
    assert!(fixture.server.path().join("tfstate/one/state").is_file());
}

#[tokio::test]
async fn a_reader_cannot_start_a_large_upload() {
    let fixture = Fixture::new().await;
    let reader = fixture.limited("backup", "tfstate/one/", true);
    let start = reader
        .create_multipart_upload()
        .bucket(BUCKET)
        .key("tfstate/one/big");
    assert_eq!(start.send().await.unwrap_err().code(), Some(DENIED));
}

#[tokio::test]
async fn a_reader_cannot_read_another_folder() {
    let fixture = Fixture::new().await;
    Fixture::put_with(&fixture.main_client(), "tfstate/two/state").await;
    let reader = fixture.limited("backup", "tfstate/one/", true);
    let read = Fixture::text_with(&reader, "tfstate/two/state").await;
    assert_eq!(read.unwrap_err(), DENIED);
}

#[tokio::test]
async fn deleting_many_refuses_keys_outside_the_folder() {
    let fixture = Fixture::new().await;
    let main = fixture.main_client();
    Fixture::put_with(&main, "staging/a").await;
    Fixture::put_with(&main, "production/a").await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    let targets = ["staging/a", "production/a"]
        .map(|key| ObjectIdentifier::builder().key(key).build().unwrap())
        .to_vec();
    let delete = Delete::builder()
        .set_objects(Some(targets))
        .build()
        .unwrap();
    let answer = staging.delete_objects().bucket(BUCKET).delete(delete);
    let answer = answer.send().await.unwrap();
    assert_eq!(answer.deleted().len(), 1);
    assert_eq!(answer.errors()[0].key(), Some("production/a"));
    assert_eq!(answer.errors()[0].code(), Some(DENIED));
    assert!(fixture.server.path().join("production/a").is_file());
}

#[tokio::test]
async fn a_part_key_cannot_copy_from_outside_its_folder() {
    let fixture = Fixture::new().await;
    Fixture::put_with(&fixture.main_client(), "production/secret").await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    let copy = staging
        .copy_object()
        .bucket(BUCKET)
        .key("staging/copy")
        .copy_source(format!("{BUCKET}/production/secret"));
    assert_eq!(copy.send().await.unwrap_err().code(), Some(DENIED));
}

#[tokio::test]
async fn a_removed_key_stops_working() {
    let fixture = Fixture::new().await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    fixture
        .state
        .apps()
        .store()
        .remove_key(BUCKET, "tachyon-staging")
        .unwrap();
    let code = Fixture::put_with(&staging, "staging/a").await;
    assert_eq!(code.as_deref(), Some("InvalidAccessKeyId"));
}

#[tokio::test]
async fn unfinished_uploads_are_listed_by_prefix() {
    let fixture = Fixture::new().await;
    let main = fixture.main_client();
    let start = main
        .create_multipart_upload()
        .bucket(BUCKET)
        .key("blobs/one");
    let upload = start.send().await.unwrap().upload_id.unwrap();
    let other = main
        .create_multipart_upload()
        .bucket(BUCKET)
        .key("else/two");
    other.send().await.unwrap();
    let list = main
        .list_multipart_uploads()
        .bucket(BUCKET)
        .prefix("blobs/one");
    let list = list.send().await.unwrap();
    let uploads = list.uploads();
    assert_eq!(uploads.len(), 1);
    assert_eq!(uploads[0].key(), Some("blobs/one"));
    assert_eq!(uploads[0].upload_id(), Some(upload.as_str()));
    assert!(uploads[0].initiated().is_some());
    assert_eq!(list.is_truncated(), Some(false));
}

#[tokio::test]
async fn a_finished_upload_is_no_longer_listed() {
    let fixture = Fixture::new().await;
    let main = fixture.main_client();
    let start = main
        .create_multipart_upload()
        .bucket(BUCKET)
        .key("blobs/one");
    let upload = start.send().await.unwrap().upload_id.unwrap();
    let part = main
        .upload_part()
        .bucket(BUCKET)
        .key("blobs/one")
        .upload_id(&upload)
        .part_number(1)
        .body(ByteStream::from_static(b"only part"))
        .send()
        .await
        .unwrap();
    let done = CompletedPart::builder()
        .part_number(1)
        .set_e_tag(part.e_tag)
        .build();
    let parts = CompletedMultipartUpload::builder().parts(done).build();
    let complete = main
        .complete_multipart_upload()
        .bucket(BUCKET)
        .key("blobs/one");
    complete
        .upload_id(&upload)
        .multipart_upload(parts)
        .send()
        .await
        .unwrap();
    let list = main
        .list_multipart_uploads()
        .bucket(BUCKET)
        .send()
        .await
        .unwrap();
    assert!(list.uploads().is_empty());
}

#[tokio::test]
async fn the_parts_of_an_upload_are_listed_in_order() {
    let fixture = Fixture::new().await;
    let main = fixture.main_client();
    let start = main
        .create_multipart_upload()
        .bucket(BUCKET)
        .key("blobs/one");
    let upload = start.send().await.unwrap().upload_id.unwrap();
    let mut tags = Vec::new();
    for (number, text) in [(2, &b"second part"[..]), (1, &b"first"[..])] {
        let sent = main
            .upload_part()
            .bucket(BUCKET)
            .key("blobs/one")
            .upload_id(&upload)
            .part_number(number)
            .body(ByteStream::from_static(text))
            .send()
            .await
            .unwrap();
        tags.push((number, sent.e_tag.unwrap(), text.len() as i64));
    }
    let list = main
        .list_parts()
        .bucket(BUCKET)
        .key("blobs/one")
        .upload_id(&upload);
    let list = list.send().await.unwrap();
    let parts = list.parts();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].part_number(), Some(1));
    assert_eq!(parts[0].e_tag(), Some(tags[1].1.as_str()));
    assert_eq!(parts[0].size(), Some(tags[1].2));
    assert_eq!(parts[1].part_number(), Some(2));
    assert_eq!(parts[1].size(), Some(tags[0].2));
    assert!(parts[1].last_modified().is_some());
}

#[tokio::test]
async fn parts_are_not_listed_for_another_key() {
    let fixture = Fixture::new().await;
    let main = fixture.main_client();
    let start = main
        .create_multipart_upload()
        .bucket(BUCKET)
        .key("blobs/one");
    let upload = start.send().await.unwrap().upload_id.unwrap();
    let list = main
        .list_parts()
        .bucket(BUCKET)
        .key("blobs/two")
        .upload_id(&upload);
    assert_eq!(list.send().await.unwrap_err().code(), Some("NoSuchUpload"));
}

#[tokio::test]
async fn a_part_key_lists_uploads_only_inside_its_folder() {
    let fixture = Fixture::new().await;
    let staging = fixture.limited("tachyon-staging", "staging/", false);
    let own = staging
        .list_multipart_uploads()
        .bucket(BUCKET)
        .prefix("staging/");
    assert!(own.send().await.is_ok());
    let all = staging.list_multipart_uploads().bucket(BUCKET);
    assert_eq!(all.send().await.unwrap_err().code(), Some(DENIED));
}
