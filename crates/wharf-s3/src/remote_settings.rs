use wharf_core::PathError;

use crate::ObjectPrefix;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteSettings {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub prefix: ObjectPrefix,
    pub path_style: bool,
}

impl RemoteSettings {
    pub fn new(
        endpoint: &str,
        region: &str,
        bucket: &str,
        prefix: &str,
    ) -> Result<Self, PathError> {
        Ok(Self {
            endpoint: endpoint.to_string(),
            region: region.to_string(),
            bucket: bucket.to_string(),
            prefix: ObjectPrefix::parse(prefix)?,
            path_style: true,
        })
    }
}
