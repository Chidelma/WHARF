mod app_server;

use std::fs;
use std::time::{Duration, SystemTime};

use app_server::{Answer, AppServer, Signer};
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use sluice_server::{AwsChunkedReader, ChunkSignature, DriveAccess, SignatureScope, SigningKey};

const CHUNK_BYTES: usize = 65_536;
const FIRST: &str = "ad80c730a21e5b8d04586a2213dd63b9a0e99e0e2307b0ade35a65485a288648";
const SECOND: &str = "0055627c9e194cb4542bae2aa5492e3c1575bbb81b612b7d234b86a503ef5497";
const LAST: &str = "b6c6ea8a5354eaf15b3cb7646744f4275b71ea724fed81ceb9323e279d449df9";

fn server() -> AppServer {
    let server = AppServer::new("work", DriveAccess::ReadWrite);
    fs::write(server.path().join("a b+c.txt"), "hello").unwrap();
    server
}

async fn get_with(signer: Signer) -> Answer {
    let request = signer.request(Method::GET, "/work/a%20b%2Bc.txt", &[], b"");
    server().answer(request).await
}

fn link(lasts: u64, age: u64) -> Signer {
    Signer {
        lasts: Some(Duration::from_secs(lasts)),
        time: SystemTime::now() - Duration::from_secs(age),
        ..AppServer::signer()
    }
}

#[tokio::test]
async fn a_signed_request_is_answered() {
    let answer = get_with(AppServer::signer()).await;
    assert_eq!(
        (answer.status, answer.body.as_str()),
        (StatusCode::OK, "hello")
    );
}

#[tokio::test]
async fn a_request_without_a_key_is_denied() {
    let request = Request::get("/").header("host", "x").body(Body::empty());
    let answer = server().answer(request.unwrap()).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(answer.code(), "AccessDenied");
}

#[tokio::test]
async fn an_unknown_key_is_refused() {
    let signer = Signer {
        access_key: String::from("SLNOBODY"),
        ..AppServer::signer()
    };
    assert_eq!(get_with(signer).await.code(), "InvalidAccessKeyId");
}

#[tokio::test]
async fn a_wrong_secret_is_refused() {
    let signer = Signer {
        secret_key: String::from("another secret"),
        ..AppServer::signer()
    };
    let answer = get_with(signer).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(answer.code(), "SignatureDoesNotMatch");
}

#[tokio::test]
async fn an_old_request_cannot_be_sent_again() {
    let signer = Signer {
        time: SystemTime::now() - Duration::from_secs(16 * 60),
        ..AppServer::signer()
    };
    assert_eq!(get_with(signer).await.code(), "RequestTimeTooSkewed");
}

#[tokio::test]
async fn a_signed_request_for_one_file_does_not_open_another() {
    let mut request = AppServer::signer().request(Method::GET, "/work/a%20b%2Bc.txt", &[], b"");
    *request.uri_mut() = "/work/other.txt".parse().unwrap();
    assert_eq!(
        server().answer(request).await.code(),
        "SignatureDoesNotMatch"
    );
}

#[tokio::test]
async fn a_signed_read_cannot_become_a_delete() {
    let server = server();
    let mut request = AppServer::signer().request(Method::GET, "/work/a%20b%2Bc.txt", &[], b"");
    *request.method_mut() = Method::DELETE;
    assert_eq!(server.answer(request).await.code(), "SignatureDoesNotMatch");
    assert!(server.path().join("a b+c.txt").exists());
}

#[tokio::test]
async fn an_amazon_header_that_is_not_signed_is_refused() {
    let mut request = AppServer::signer().request(Method::PUT, "/work/new.txt", &[], b"");
    let source = "/work/a%20b%2Bc.txt".parse().unwrap();
    request.headers_mut().insert("x-amz-copy-source", source);
    assert_eq!(server().answer(request).await.code(), "AccessDenied");
}

#[tokio::test]
async fn a_changed_body_keeps_nothing() {
    let server = server();
    let mut request = AppServer::signer().request(Method::PUT, "/work/new.txt", &[], b"good");
    *request.body_mut() = Body::from("evil");
    let answer = server.answer(request).await;
    assert_eq!(answer.code(), "XAmzContentSHA256Mismatch");
    assert!(!server.path().join("new.txt").exists());
}

#[tokio::test]
async fn a_changed_delete_list_deletes_nothing() {
    let server = server();
    let mut request = AppServer::signer().request(Method::POST, "/work?delete", &[], b"<Delete/>");
    let list = "<Delete><Object><Key>a b+c.txt</Key></Object></Delete>";
    *request.body_mut() = Body::from(list);
    assert_eq!(
        server.answer(request).await.code(),
        "XAmzContentSHA256Mismatch"
    );
    assert!(server.path().join("a b+c.txt").exists());
}

#[tokio::test]
async fn the_old_signature_method_is_refused() {
    let request = Request::get("/")
        .header("host", "x")
        .header("authorization", "AWS key:signature")
        .body(Body::empty());
    assert_eq!(
        server().answer(request.unwrap()).await.code(),
        "InvalidRequest"
    );
}

#[tokio::test]
async fn a_broken_authorization_is_refused() {
    let request = Request::get("/")
        .header("host", "x")
        .header("authorization", "AWS4-HMAC-SHA256 Credential=a/b")
        .body(Body::empty());
    let answer = server().answer(request.unwrap()).await;
    assert_eq!(answer.code(), "AuthorizationHeaderMalformed");
}

#[tokio::test]
async fn a_signed_link_opens_a_file() {
    let answer = get_with(link(600, 300)).await;
    assert_eq!(
        (answer.status, answer.body.as_str()),
        (StatusCode::OK, "hello")
    );
}

#[tokio::test]
async fn a_signed_link_ends() {
    let answer = get_with(link(60, 61)).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert!(answer.body.contains("Request has expired"));
}

#[tokio::test]
async fn a_signed_link_for_more_than_a_week_is_refused() {
    let answer = get_with(link(8 * 24 * 60 * 60, 0)).await;
    assert_eq!(answer.code(), "AuthorizationHeaderMalformed");
}

#[tokio::test]
async fn a_signed_link_can_take_an_upload() {
    let server = server();
    let mut request = link(600, 0).request(Method::PUT, "/work/up.txt", &[], b"");
    *request.body_mut() = Body::from("from a browser");
    let length = "14".parse().unwrap();
    request.headers_mut().insert("content-length", length);
    assert_eq!(server.answer(request).await.status, StatusCode::OK);
    assert_eq!(
        fs::read_to_string(server.path().join("up.txt")).unwrap(),
        "from a browser"
    );
}

#[tokio::test]
async fn an_app_on_a_drive_that_is_away_must_wait() {
    let server = server();
    let request = AppServer::signer().request(Method::GET, "/work", &[], b"");
    let answer = AppServer::ask(server.state(false), request).await;
    assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(answer.code(), "ServiceUnavailable");
}

fn example_signature() -> ChunkSignature {
    let scope = "AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request";
    let scope = SignatureScope::parse(scope).ok().unwrap();
    ChunkSignature {
        key: SigningKey::of("wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY", &scope),
        time: String::from("20130524T000000Z"),
        scope: scope.text(),
        previous: String::from("4f232c4386841ef735655705268965c44a0e4690baa4adea153f7db9fa80a0a9"),
    }
}

fn chunk(size: usize, signature: &str) -> Vec<u8> {
    let start = format!("{size:x};chunk-signature={signature}\r\n").into_bytes();
    [start, vec![b'a'; size], b"\r\n".to_vec()].concat()
}

#[test]
fn the_signed_chunks_of_the_amazon_example_are_right() {
    let mut reader = AwsChunkedReader::new(Some(example_signature()));
    let mut out = Vec::new();
    let body = [
        chunk(CHUNK_BYTES, FIRST),
        chunk(1024, SECOND),
        chunk(0, LAST),
    ]
    .concat();
    reader.push(&body, &mut out).ok().unwrap();
    assert!(reader.finish().is_ok());
    assert_eq!(out.len(), 66_560);
}

#[test]
fn a_changed_chunk_is_refused() {
    let mut reader = AwsChunkedReader::new(Some(example_signature()));
    let mut body = chunk(CHUNK_BYTES, FIRST);
    body[100] = b'b';
    assert!(reader.push(&body, &mut Vec::new()).is_err());
}

#[test]
fn a_chunk_without_a_signature_is_refused() {
    let mut reader = AwsChunkedReader::new(Some(example_signature()));
    assert!(reader.push(b"1\r\na\r\n", &mut Vec::new()).is_err());
}
