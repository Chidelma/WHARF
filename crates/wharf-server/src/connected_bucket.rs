use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConnectedBucket {
    pub id: String,
    pub name: String,
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    #[serde(default = "ConnectedBucket::profile_default")]
    pub profile: String,
    #[serde(default = "ConnectedBucket::path_style_default")]
    pub path_style: bool,
}

impl ConnectedBucket {
    pub const DEFAULT_PROFILE: &'static str = "default";

    fn profile_default() -> String {
        Self::DEFAULT_PROFILE.to_string()
    }

    fn path_style_default() -> bool {
        true
    }
}
