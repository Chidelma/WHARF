use std::fs;
use std::path::PathBuf;

use axum::body::Body;
use axum::http::{Request, Response, StatusCode};
use http_body_util::BodyExt;
use sluice_server::{
    DriveCatalog, NetworkFolders, ServerConfig, ServerOptions, ServerState, VolumeSource, WebApp,
};
use tempfile::TempDir;
use tower::ServiceExt;

const PAGE: &str = "<!doctype html><title>Sluice</title>";

fn web_folder() -> TempDir {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join("index.html"), PAGE).unwrap();
    folder
}

fn options(web: PathBuf) -> ServerOptions {
    ServerOptions {
        listen: "127.0.0.1:8080".parse().unwrap(),
        s3_listen: "127.0.0.1:9000".parse().unwrap(),
        web,
        hosts: vec![String::from("nas.local")],
        config: None,
    }
}

async fn send(request: Request<Body>) -> Response<Body> {
    let folder = web_folder();
    let state = ServerState::new(
        DriveCatalog::new(
            ServerConfig {
                admin_from: vec![sluice_accounts::AddressRange::parse("127.0.0.1").unwrap()],
                ..ServerConfig::default()
            },
            NetworkFolders::fixed(vec![std::env::temp_dir()]),
        ),
        VolumeSource::fixed(Vec::new()),
    );
    WebApp::router(&options(folder.path().to_path_buf()), state)
        .layer(axum::Extension(axum::extract::ConnectInfo(
            std::net::SocketAddr::from(([127, 0, 0, 1], 50000)),
        )))
        .oneshot(request)
        .await
        .unwrap()
}

fn get(path: &str, host: &str) -> Request<Body> {
    Request::get(path)
        .header("host", host)
        .body(Body::empty())
        .unwrap()
}

fn get_from(path: &str, host: &str, origin: &str) -> Request<Body> {
    Request::get(path)
        .header("host", host)
        .header("origin", origin)
        .body(Body::empty())
        .unwrap()
}

async fn text_of(response: Response<Body>) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[tokio::test]
async fn home_page_is_served() {
    let response = send(get("/", "localhost:8080")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(text_of(response).await, PAGE);
}

#[tokio::test]
async fn health_answers_ok() {
    let response = send(get("/api/health", "nas.local:8080")).await;
    let report: serde_json::Value = serde_json::from_str(&text_of(response).await).unwrap();
    assert_eq!(report["status"], "ok");
}

#[tokio::test]
async fn unknown_host_is_refused() {
    let response = send(get("/", "attacker.example")).await;
    assert_eq!(response.status(), StatusCode::MISDIRECTED_REQUEST);
}

#[tokio::test]
async fn missing_host_is_refused() {
    let request = Request::get("/").body(Body::empty()).unwrap();
    assert_eq!(
        send(request).await.status(),
        StatusCode::MISDIRECTED_REQUEST
    );
}

#[tokio::test]
async fn other_origin_is_refused() {
    let response = send(get_from(
        "/api/health",
        "localhost:8080",
        "http://attacker.example",
    ))
    .await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn same_origin_is_served() {
    let response = send(get_from(
        "/api/health",
        "localhost:8080",
        "http://localhost:8080",
    ))
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn refused_request_has_no_cors_header() {
    let response = send(get_from("/", "localhost:8080", "http://attacker.example")).await;
    assert!(
        response
            .headers()
            .get("access-control-allow-origin")
            .is_none()
    );
}

#[tokio::test]
async fn pages_are_not_sniffed() {
    let response = send(get("/", "localhost:8080")).await;
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
}

#[tokio::test]
async fn browsers_check_for_new_page_files() {
    let response = send(get("/", "localhost:8080")).await;
    assert_eq!(response.headers()["cache-control"], "no-cache");
}

#[tokio::test]
async fn pages_cannot_be_framed() {
    let response = send(get("/", "localhost:8080")).await;
    assert_eq!(response.headers()["x-frame-options"], "DENY");
}

#[tokio::test]
async fn missing_file_is_not_found() {
    let response = send(get("/nothing.js", "localhost:8080")).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn path_outside_the_folder_is_not_served() {
    let response = send(get("/../../etc/passwd", "localhost:8080")).await;
    assert_ne!(response.status(), StatusCode::OK);
}
