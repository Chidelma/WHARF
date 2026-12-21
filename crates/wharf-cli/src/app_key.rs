use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct AppKey {
    pub name: String,
    pub access_key: String,
    pub secret_key: String,
    #[serde(default)]
    pub key_name: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub read_only: bool,
}

impl AppKey {
    const REGION: &'static str = "us-east-1";
    const WHOLE_BUCKET: &'static str = "the whole bucket";

    pub fn lines(&self, address: &str) -> String {
        format!(
            "AWS_ACCESS_KEY_ID={}\nAWS_SECRET_ACCESS_KEY={}\nAWS_REGION={}\nAWS_ENDPOINT_URL_S3={address}\nWHARF_BUCKET={}\nWHARF_PREFIX={}\n",
            self.access_key,
            self.secret_key,
            Self::REGION,
            self.name,
            self.prefix
        )
    }

    pub fn folder_text(&self) -> String {
        match self.prefix.is_empty() {
            true => String::from(Self::WHOLE_BUCKET),
            false => self.prefix.clone(),
        }
    }

    pub fn access_text(&self) -> &'static str {
        match self.read_only {
            true => "read only",
            false => "read and write",
        }
    }
}
