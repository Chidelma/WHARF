mod app_server;

use std::fs;

use app_server::{Answer, AppServer};
use axum::http::{Method, StatusCode};
use sluice_server::{DriveAccess, ServerState};
use std::sync::Arc;

const HALF: &[u8] = &[b'x'; 60];

struct Fixture {
    server: AppServer,
    state: Arc<ServerState>,
}

impl Fixture {
    fn new(file_bytes: Option<u64>, space_bytes: Option<u64>) -> Self {
        let access = DriveAccess::ReadWrite;
        let server = AppServer::with_limits("work", access, file_bytes, space_bytes);
        let state = server.state(true);
        Self { server, state }
    }

    async fn send(&self, method: Method, address: &str, body: &[u8]) -> Answer {
        let length = body.len().to_string();
        let headers = [("content-length", length.as_str())];
        let request = AppServer::signer().request(method, address, &headers, body);
        AppServer::ask(Arc::clone(&self.state), request).await
    }

    async fn put(&self, address: &str, body: &[u8]) -> Answer {
        self.send(Method::PUT, address, body).await
    }

    fn has(&self, name: &str) -> bool {
        self.server.path().join(name).exists()
    }
}

#[tokio::test]
async fn a_file_over_the_limit_is_too_large() {
    let fixture = Fixture::new(Some(50), None);
    let answer = fixture.put("/work/big.bin", HALF).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(answer.code(), "EntityTooLarge");
    assert!(!fixture.has("big.bin"));
}

#[tokio::test]
async fn an_app_cannot_use_more_than_its_space() {
    let fixture = Fixture::new(None, Some(100));
    assert_eq!(
        fixture.put("/work/a.bin", HALF).await.status,
        StatusCode::OK
    );
    let answer = fixture.put("/work/b.bin", HALF).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(answer.code(), "QuotaExceeded");
    assert!(!fixture.has("b.bin"));
}

#[tokio::test]
async fn a_deleted_object_gives_its_space_back_at_once() {
    let fixture = Fixture::new(None, Some(100));
    fixture.put("/work/a.bin", HALF).await;
    fixture.send(Method::DELETE, "/work/a.bin", b"").await;
    let answer = fixture.put("/work/b.bin", HALF).await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn a_limited_app_must_say_how_much_it_sends() {
    let fixture = Fixture::new(Some(50), None);
    let request = AppServer::signer().request(Method::PUT, "/work/a.bin", &[], b"x");
    let answer = AppServer::ask(Arc::clone(&fixture.state), request).await;
    assert_eq!(answer.status, StatusCode::LENGTH_REQUIRED);
    assert_eq!(answer.code(), "MissingContentLength");
}

#[tokio::test]
async fn a_body_longer_than_its_length_is_stopped() {
    let fixture = Fixture::new(Some(50), None);
    let headers = [("content-length", "5")];
    let request = AppServer::signer().request(Method::PUT, "/work/a.bin", &headers, HALF);
    let answer = AppServer::ask(Arc::clone(&fixture.state), request).await;
    assert_eq!(answer.code(), "IncompleteBody");
    assert!(!fixture.has("a.bin"));
}

#[tokio::test]
async fn the_parts_of_an_upload_count_together() {
    let fixture = Fixture::new(Some(100), None);
    let start = fixture.send(Method::POST, "/work/a.bin?uploads", b"").await;
    let id = start.values("UploadId").remove(0);
    let part = |number: u32| format!("/work/a.bin?partNumber={number}&uploadId={id}");
    assert_eq!(fixture.put(&part(1), HALF).await.status, StatusCode::OK);
    assert_eq!(fixture.put(&part(1), HALF).await.status, StatusCode::OK);
    assert_eq!(fixture.put(&part(2), HALF).await.code(), "EntityTooLarge");
}

#[tokio::test]
async fn a_copy_counts_for_the_space() {
    let fixture = Fixture::new(None, Some(100));
    fs::write(fixture.server.path().join("a.bin"), HALF).unwrap();
    let headers = [("x-amz-copy-source", "/work/a.bin")];
    let request = AppServer::signer().request(Method::PUT, "/work/b.bin", &headers, b"");
    let answer = AppServer::ask(Arc::clone(&fixture.state), request).await;
    assert_eq!(answer.code(), "QuotaExceeded");
}
