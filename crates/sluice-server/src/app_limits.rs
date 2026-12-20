use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppLimits {
    #[serde(default)]
    pub file_bytes: Option<u64>,
    #[serde(default)]
    pub space_bytes: Option<u64>,
}
