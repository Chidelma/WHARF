use std::net::SocketAddr;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{AdminNetwork, ConnectedBucket, PeopleSource, SharedDrive};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServerConfig {
    #[serde(default)]
    pub shared_drives: Vec<SharedDrive>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connected_buckets: Vec<ConnectedBucket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listen: Option<SocketAddr>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub s3_listen: Option<SocketAddr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hosts: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub admin_from: Vec<AdminNetwork>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people_from: Option<PeopleSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vaults_folder: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_folder: Option<PathBuf>,
}
