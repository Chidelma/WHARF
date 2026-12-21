use std::fs;
use std::path::Path;

use hyper_util::rt::{TokioExecutor, TokioIo};
use hyper_util::server::conn::auto::Builder as ConnectionBuilder;
use s3s::auth::SimpleAuth;
use s3s::service::S3ServiceBuilder;
use s3s_fs::FileSystem;
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use wharf_s3::{AccessKey, RemoteSettings, RemoteStore};

pub struct TestServer {
    pub endpoint: String,
    _root: TempDir,
    task: JoinHandle<()>,
}

impl TestServer {
    pub const BUCKET: &'static str = "wharf-test";
    const CREDENTIALS_FILE: &'static str = "credentials";
    pub const KEY_ID: &'static str = "test-key";
    pub const SECRET: &'static str = "test-secret-value";
    const REGION: &'static str = "us-east-1";

    pub async fn start() -> Self {
        let root = TempDir::new().unwrap();
        fs::create_dir(root.path().join(Self::BUCKET)).unwrap();
        let mut builder = S3ServiceBuilder::new(FileSystem::new(root.path()).unwrap());
        builder.set_auth(SimpleAuth::from_single(Self::KEY_ID, Self::SECRET));
        let service = builder.build();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let task = tokio::spawn(async move {
            let server = ConnectionBuilder::new(TokioExecutor::new());
            loop {
                let (socket, _) = listener.accept().await.unwrap();
                let connection = server
                    .serve_connection(TokioIo::new(socket), service.clone())
                    .into_owned();
                tokio::spawn(async move {
                    let _ = connection.await;
                });
            }
        });
        Self {
            endpoint,
            _root: root,
            task,
        }
    }

    pub fn store(&self, prefix: &str) -> RemoteStore {
        self.store_with_key(prefix, &Self::access_key())
    }

    pub fn access_key() -> AccessKey {
        AccessKey::new(Self::KEY_ID, Self::SECRET)
    }

    pub fn settings(&self, prefix: &str) -> RemoteSettings {
        RemoteSettings::new(&self.endpoint, Self::REGION, Self::BUCKET, prefix).unwrap()
    }

    pub fn store_with_key(&self, prefix: &str, key: &AccessKey) -> RemoteStore {
        RemoteStore::connect(&self.settings(prefix), key)
    }

    pub fn profile_text(name: &str, secret: &str) -> String {
        format!(
            "[{name}]\naws_access_key_id = {}\naws_secret_access_key = {secret}\n",
            Self::KEY_ID
        )
    }

    pub fn write_profiles(folder: &Path, profiles: &[(&str, &str)]) {
        let text: String = profiles
            .iter()
            .map(|(name, secret)| Self::profile_text(name, secret))
            .collect();
        fs::write(folder.join(Self::CREDENTIALS_FILE), text).unwrap();
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}
