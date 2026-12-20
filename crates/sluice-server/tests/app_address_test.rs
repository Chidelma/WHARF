mod app_server;

use std::sync::Arc;

use app_server::{Answer, AppServer, Signer};
use axum::http::{Method, StatusCode};
use sluice_server::{DriveAccess, S3App, ServerState};
use tower::ServiceExt;

const FAR: &str = "192.168.1.7";

struct Fixture {
    _server: AppServer,
    state: Arc<ServerState>,
}

impl Fixture {
    fn new() -> Self {
        let server = AppServer::new("work", DriveAccess::ReadWrite);
        let state = server.state(true);
        Self {
            _server: server,
            state,
        }
    }

    async fn list(&self, address: &str, signer: Signer) -> Answer {
        let request = signer.request(Method::GET, "/work", &[], b"");
        let state = Arc::clone(&self.state);
        AppServer::ask_from(state, address.parse().unwrap(), request).await
    }

    fn refused(&self) -> Option<String> {
        let report = self.state.apps().report(self.state.catalog());
        let refused = report.apps.into_iter().next().unwrap().refused;
        refused.map(|refused| refused.address)
    }
}

#[tokio::test]
async fn an_address_in_a_group_is_let_in() {
    let fixture = Fixture::new();
    let answer = fixture.list("127.0.0.1", AppServer::signer()).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!(fixture.refused(), None);
}

#[tokio::test]
async fn another_address_is_refused_and_shown_to_the_admin() {
    let fixture = Fixture::new();
    let answer = fixture.list(FAR, AppServer::signer()).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(answer.code(), "AccessDenied");
    assert!(answer.body.contains(FAR));
    assert_eq!(fixture.refused().as_deref(), Some(FAR));
}

#[tokio::test]
async fn an_address_is_not_shown_once_it_is_allowed() {
    let fixture = Fixture::new();
    fixture.list(FAR, AppServer::signer()).await;
    let request = serde_json::from_str(r#"{"rules":[{"from":"192.168.1.0/24"}]}"#).unwrap();
    fixture.state.apps().save_group("near", &request).unwrap();
    assert_eq!(fixture.refused(), None);
    let answer = fixture.list(FAR, AppServer::signer()).await;
    assert_eq!(answer.status, StatusCode::OK);
}

#[tokio::test]
async fn a_wrong_key_leaves_no_address() {
    let fixture = Fixture::new();
    let signer = Signer {
        secret_key: String::from("wrong"),
        ..AppServer::signer()
    };
    let answer = fixture.list(FAR, signer).await;
    assert_eq!(answer.code(), "SignatureDoesNotMatch");
    assert_eq!(fixture.refused(), None);
}

#[tokio::test]
async fn a_proxy_header_does_not_change_the_address() {
    let fixture = Fixture::new();
    let headers = [("x-forwarded-for", "127.0.0.1")];
    let request = AppServer::signer().request(Method::GET, "/work", &headers, b"");
    let state = Arc::clone(&fixture.state);
    let answer = AppServer::ask_from(state, FAR.parse().unwrap(), request).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn a_request_without_an_address_is_refused() {
    let fixture = Fixture::new();
    let request = AppServer::signer().request(Method::GET, "/work", &[], b"");
    let router = S3App::router(Arc::clone(&fixture.state));
    let answer = router.oneshot(request).await.unwrap();
    assert_eq!(answer.status(), StatusCode::FORBIDDEN);
}
