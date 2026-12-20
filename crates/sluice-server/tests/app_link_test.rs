#![cfg(unix)]

mod app_server;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use app_server::{Answer, AppServer};
use axum::http::{Method, StatusCode};
use sluice_server::DriveAccess;

struct Fixture {
    server: AppServer,
    other: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let server = AppServer::new("work", DriveAccess::ReadWrite);
        let other = server.drive.path().join("Apps/other");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("plan.txt"), "private").unwrap();
        symlink(&other, server.path().join("out")).unwrap();
        symlink(other.join("plan.txt"), server.path().join("plan.txt")).unwrap();
        Self { server, other }
    }

    async fn send(&self, method: Method, address: &str, headers: &[(&str, &str)]) -> Answer {
        let request = AppServer::signer().request(method, address, headers, b"");
        self.server.answer(request).await
    }

    fn plan(&self) -> String {
        fs::read_to_string(self.other.join("plan.txt")).unwrap()
    }
}

#[tokio::test]
async fn a_linked_folder_is_not_read() {
    let fixture = Fixture::new();
    let answer = fixture.send(Method::GET, "/work/out/plan.txt", &[]).await;
    assert_ne!(answer.status, StatusCode::OK);
    assert!(!answer.body.contains("private"));
}

#[tokio::test]
async fn a_linked_file_is_not_read() {
    let fixture = Fixture::new();
    let answer = fixture.send(Method::GET, "/work/plan.txt", &[]).await;
    assert_ne!(answer.status, StatusCode::OK);
    assert!(!answer.body.contains("private"));
}

#[tokio::test]
async fn links_are_not_listed() {
    let fixture = Fixture::new();
    let answer = fixture.send(Method::GET, "/work?list-type=2", &[]).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.values("Key").is_empty());
}

#[tokio::test]
async fn nothing_is_written_through_a_link() {
    let fixture = Fixture::new();
    fixture.send(Method::PUT, "/work/out/new.txt", &[]).await;
    fixture.send(Method::PUT, "/work/plan.txt", &[]).await;
    assert!(!fixture.other.join("new.txt").exists());
    assert_eq!(fixture.plan(), "private");
}

#[tokio::test]
async fn nothing_is_copied_through_a_link() {
    let fixture = Fixture::new();
    let source = [("x-amz-copy-source", "work/out/plan.txt")];
    let answer = fixture.send(Method::PUT, "/work/mine.txt", &source).await;
    assert_ne!(answer.status, StatusCode::OK);
    assert!(!fixture.server.path().join("mine.txt").exists());
}

#[tokio::test]
async fn nothing_is_deleted_through_a_link() {
    let fixture = Fixture::new();
    fixture
        .send(Method::DELETE, "/work/out/plan.txt", &[])
        .await;
    fixture.send(Method::DELETE, "/work/plan.txt", &[]).await;
    assert_eq!(fixture.plan(), "private");
}
