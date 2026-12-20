#![allow(dead_code)]

use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use aws_credential_types::Credentials;
use aws_sigv4::http_request::{
    PayloadChecksumKind, PercentEncodingMode, SignableBody, SignableRequest, SignatureLocation,
    SigningSettings, UriPathNormalizationMode, sign,
};
use aws_sigv4::sign::v4::SigningParams;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use sluice_accounts::AppStore;
use sluice_server::{
    AppBoard, DriveAccess, DriveCatalog, NetworkFolders, S3App, ServerConfig, ServerState,
    SharedDrive, VolumeSource,
};
use tempfile::TempDir;
use tower::ServiceExt;

pub struct Answer {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: String,
}

impl Answer {
    pub fn values(&self, tag: &str) -> Vec<String> {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        self.body
            .split(&open)
            .skip(1)
            .map(|part| part.split(&close).next().unwrap().to_string())
            .collect()
    }

    pub fn code(&self) -> String {
        self.values("Code").join(",")
    }
}

pub struct Signer {
    pub access_key: String,
    pub secret_key: String,
    pub time: SystemTime,
    pub lasts: Option<Duration>,
}

impl Signer {
    const HASH: &'static str = "x-amz-content-sha256";
    const HOST: &'static str = "localhost:9000";

    pub fn request(
        &self,
        method: Method,
        address: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Request<Body> {
        let hash = headers.iter().find(|(name, _)| *name == Self::HASH);
        let whole = match self.lasts {
            Some(_) => SignableBody::UnsignedPayload,
            None => SignableBody::Bytes(body),
        };
        let payload = hash.map_or(whole, |(_, hash)| {
            SignableBody::Precomputed(hash.to_string())
        });
        let mut request = Request::builder()
            .method(method)
            .uri(format!("http://{}{address}", Self::HOST))
            .header("host", Self::HOST);
        for (name, value) in headers.iter().filter(|(name, _)| *name != Self::HASH) {
            request = request.header(*name, *value);
        }
        let mut request = request.body(Body::from(body.to_vec())).unwrap();
        self.sign(&mut request, payload);
        request
    }

    fn sign(&self, request: &mut Request<Body>, payload: SignableBody<'_>) {
        let keys = Credentials::new(&self.access_key, &self.secret_key, None, None, "tests");
        let identity = keys.into();
        let mut settings = SigningSettings::default();
        settings.percent_encoding_mode = PercentEncodingMode::Single;
        settings.uri_path_normalization_mode = UriPathNormalizationMode::Disabled;
        settings.payload_checksum_kind = PayloadChecksumKind::XAmzSha256;
        settings.expires_in = self.lasts;
        settings.signature_location = match self.lasts {
            Some(_) => SignatureLocation::QueryParams,
            None => SignatureLocation::Headers,
        };
        let params = SigningParams::builder()
            .identity(&identity)
            .region("us-east-1")
            .name("s3")
            .time(self.time)
            .settings(settings)
            .build()
            .unwrap()
            .into();
        let uri = request.uri().to_string();
        let headers: Vec<(String, String)> = request
            .headers()
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_str().unwrap().to_string()))
            .collect();
        let signable = SignableRequest::new(
            request.method().as_str(),
            uri,
            headers
                .iter()
                .map(|(name, value)| (name.as_str(), value.as_str())),
            payload,
        )
        .unwrap();
        let (instructions, _) = sign(signable, &params).unwrap().into_parts();
        instructions.apply_to_request_http1x(request);
    }
}

pub struct AppServer {
    pub name: String,
    pub drive: TempDir,
    settings: TempDir,
    folder: PathBuf,
    access: DriveAccess,
}

impl AppServer {
    pub const ACCESS_KEY: &'static str = "SLTESTKEYTESTKEYTEST";
    pub const NEAR: &'static str = "127.0.0.1";
    pub const SECRET_KEY: &'static str = "a-secret-for-the-tests";

    pub fn new(name: &str, access: DriveAccess) -> Self {
        Self::with_limits(name, access, None, None)
    }

    pub fn with_limits(
        name: &str,
        access: DriveAccess,
        file_bytes: Option<u64>,
        space_bytes: Option<u64>,
    ) -> Self {
        let drive = TempDir::new().unwrap();
        let settings = TempDir::new().unwrap();
        let folder = drive.path().join("Apps").join(name);
        fs::create_dir_all(&folder).unwrap();
        let app = json!({
            "name": name, "drive": drive.path(), "access_key": Self::ACCESS_KEY,
            "groups": ["near"], "secret_key": Self::SECRET_KEY, "file_bytes": file_bytes, "space_bytes": space_bytes
        });
        let near = json!({ "name": "near", "rules": [{ "from": Self::NEAR, "port": 9000 }] });
        let book = json!({ "apps": [app], "groups": [near] });
        fs::write(settings.path().join("apps.json"), book.to_string()).unwrap();
        Self {
            name: name.to_string(),
            drive,
            settings,
            folder,
            access,
        }
    }

    pub fn path(&self) -> &Path {
        &self.folder
    }

    pub fn state(&self, shared: bool) -> Arc<ServerState> {
        let drive = SharedDrive {
            path: self.drive.path().to_path_buf(),
            access: self.access,
        };
        let config = ServerConfig {
            shared_drives: shared.then_some(drive).into_iter().collect(),
            ..ServerConfig::default()
        };
        let folders = NetworkFolders::fixed(vec![std::env::temp_dir()]);
        let store = AppStore::open(self.settings.path().join("apps.json")).unwrap();
        let state = ServerState::new(
            DriveCatalog::new(config, folders),
            VolumeSource::fixed(Vec::new()),
        );
        let apps = AppBoard::new(store, "127.0.0.1:9000".parse().unwrap());
        Arc::new(state.with_apps(apps))
    }

    pub fn signer() -> Signer {
        Signer {
            access_key: String::from(Self::ACCESS_KEY),
            secret_key: String::from(Self::SECRET_KEY),
            time: SystemTime::now(),
            lasts: None,
        }
    }

    pub async fn answer(&self, request: Request<Body>) -> Answer {
        Self::ask(self.state(true), request).await
    }

    pub async fn ask(state: Arc<ServerState>, request: Request<Body>) -> Answer {
        Self::ask_from(state, Self::NEAR.parse().unwrap(), request).await
    }

    pub async fn ask_from(
        state: Arc<ServerState>,
        address: IpAddr,
        mut request: Request<Body>,
    ) -> Answer {
        let peer = SocketAddr::new(address, 50000);
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = S3App::router(state).oneshot(request).await.unwrap();
        let (parts, body) = response.into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        Answer {
            status: parts.status,
            headers: parts.headers,
            body: String::from_utf8_lossy(&body).to_string(),
        }
    }

    pub async fn send(
        &self,
        method: Method,
        address: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Answer {
        let request = Self::signer().request(method, address, headers, body);
        self.answer(request).await
    }
}
