use std::net::SocketAddr;

use serde::{Deserialize, Serialize};

use sluice_accounts::AddressRange;

use crate::{ConnectedBucket, PeopleSetup, PeopleSource, SharedDrive};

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
    pub admin_from: Vec<AddressRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people_from: Option<PeopleSource>,
    #[serde(default, skip_serializing_if = "PeopleSetup::is_empty")]
    pub people: PeopleSetup,
}
