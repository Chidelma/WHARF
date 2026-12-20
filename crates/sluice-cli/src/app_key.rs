use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct AppKey {
    pub name: String,
    pub access_key: String,
    pub secret_key: String,
}

impl AppKey {
    const REGION: &'static str = "us-east-1";

    pub fn lines(&self, address: &str) -> String {
        format!(
            "AWS_ACCESS_KEY_ID={}\nAWS_SECRET_ACCESS_KEY={}\nAWS_REGION={}\nAWS_ENDPOINT_URL_S3={address}\nSLUICE_BUCKET={}\n",
            self.access_key,
            self.secret_key,
            Self::REGION,
            self.name
        )
    }
}
