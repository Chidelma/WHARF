mod app_server;

use std::net::SocketAddr;
use std::time::Duration;

use app_server::AppServer;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_s3::error::ProvideErrorMetadata;
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart, Delete, ObjectIdentifier};
use sluice_server::{DriveAccess, S3App};
use tokio::net::TcpListener;

const BUCKET: &str = "work";
const KEY: &str = "docs/a b+c é.txt";

struct Fixture {
    server: AppServer,
    client: Client,
}

impl Fixture {
    async fn new() -> Self {
        Self::with_secret(AppServer::SECRET_KEY).await
    }

    async fn with_secret(secret: &str) -> Self {
        let server = AppServer::new(BUCKET, DriveAccess::ReadWrite);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = S3App::router(server.state(true));
        let app = app.into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let keys = Credentials::new(AppServer::ACCESS_KEY, secret, None, None, "tests");
        let config = aws_sdk_s3::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new("eu-west-1"))
            .credentials_provider(keys)
            .endpoint_url(format!("http://{address}"))
            .force_path_style(true)
            .build();
        Self {
            server,
            client: Client::from_conf(config),
        }
    }

    async fn put(&self, key: &str, text: &'static str) {
        let body = ByteStream::from_static(text.as_bytes());
        let put = self.client.put_object().bucket(BUCKET).key(key);
        put.body(body)
            .content_type("text/x-note")
            .metadata("color", "blue")
            .send()
            .await
            .unwrap();
    }

    async fn part(&self, upload: &str, number: i32, text: &'static str) -> CompletedPart {
        let part = self.client.upload_part().bucket(BUCKET).key("big.bin");
        let sent = part
            .upload_id(upload)
            .part_number(number)
            .body(ByteStream::from_static(text.as_bytes()))
            .send()
            .await
            .unwrap();
        CompletedPart::builder()
            .part_number(number)
            .set_e_tag(sent.e_tag)
            .build()
    }

    async fn text_of(&self, key: &str) -> String {
        let answer = self.client.get_object().bucket(BUCKET).key(key);
        let body = answer.send().await.unwrap().body.collect().await.unwrap();
        String::from_utf8(body.to_vec()).unwrap()
    }
}

#[tokio::test]
async fn the_sdk_sees_one_bucket() {
    let fixture = Fixture::new().await;
    let answer = fixture.client.list_buckets().send().await.unwrap();
    let names: Vec<_> = answer.buckets().iter().map(|one| one.name()).collect();
    assert_eq!(names, [Some(BUCKET)]);
}

#[tokio::test]
async fn the_sdk_gets_back_what_it_put() {
    let fixture = Fixture::new().await;
    fixture.put(KEY, "hello").await;
    let head = fixture.client.head_object().bucket(BUCKET).key(KEY);
    let head = head.send().await.unwrap();
    assert_eq!(fixture.text_of(KEY).await, "hello");
    assert_eq!(head.content_type(), Some("text/x-note"));
    assert_eq!(head.metadata().unwrap()["color"], "blue");
    assert!(fixture.server.path().join(KEY).is_file());
}

#[tokio::test]
async fn the_sdk_lists_and_deletes() {
    let fixture = Fixture::new().await;
    fixture.put("a.txt", "a").await;
    fixture.put(KEY, "b").await;
    let list = fixture.client.list_objects_v2().bucket(BUCKET);
    let list = list.send().await.unwrap();
    let keys: Vec<_> = list.contents().iter().filter_map(|one| one.key()).collect();
    assert_eq!(keys, ["a.txt", KEY]);
    let objects = keys.iter().map(|key| {
        let object = ObjectIdentifier::builder().key(*key);
        object.build().unwrap()
    });
    let delete = Delete::builder().set_objects(Some(objects.collect()));
    let request = fixture.client.delete_objects().bucket(BUCKET);
    let gone = request.delete(delete.build().unwrap()).send().await;
    assert_eq!(gone.unwrap().deleted().len(), 2);
    assert!(!fixture.server.path().join("docs").exists());
}

#[tokio::test]
async fn the_sdk_uploads_in_parts() {
    let fixture = Fixture::new().await;
    let start = fixture.client.create_multipart_upload().bucket(BUCKET);
    let start = start.key("big.bin").send().await.unwrap();
    let upload = start.upload_id().unwrap();
    let parts = vec![
        fixture.part(upload, 1, "hel").await,
        fixture.part(upload, 2, "lo").await,
    ];
    let parts = CompletedMultipartUpload::builder().set_parts(Some(parts));
    let finish = fixture.client.complete_multipart_upload().bucket(BUCKET);
    let finish = finish.key("big.bin").upload_id(upload);
    finish.multipart_upload(parts.build()).send().await.unwrap();
    assert_eq!(fixture.text_of("big.bin").await, "hello");
}

#[tokio::test]
async fn the_sdk_copies_inside_its_bucket() {
    let fixture = Fixture::new().await;
    fixture.put("a.txt", "hello").await;
    let copy = fixture.client.copy_object().bucket(BUCKET).key("b.txt");
    copy.copy_source("work/a.txt").send().await.unwrap();
    assert_eq!(fixture.text_of("b.txt").await, "hello");
}

#[tokio::test]
async fn the_sdk_makes_a_link_that_is_taken() {
    let fixture = Fixture::new().await;
    fixture.put(KEY, "hello").await;
    let lasts = PresigningConfig::expires_in(Duration::from_secs(60)).unwrap();
    let get = fixture.client.get_object().bucket(BUCKET).key(KEY);
    let link = get.presigned(lasts).await.unwrap();
    let request = axum::http::Request::get(link.uri())
        .header("host", link.uri().split('/').nth(2).unwrap())
        .body(axum::body::Body::empty());
    let answer = fixture.server.answer(request.unwrap()).await;
    assert_eq!(answer.body, "hello");
}

#[tokio::test]
async fn the_sdk_hears_that_a_secret_is_wrong() {
    let fixture = Fixture::with_secret("wrong").await;
    let list = fixture.client.list_objects_v2().bucket(BUCKET).send().await;
    assert_eq!(list.unwrap_err().code(), Some("SignatureDoesNotMatch"));
}
