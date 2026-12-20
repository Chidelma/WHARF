use serde::Deserialize;
use sluice_accounts::{AddressRange, GroupRule};

use crate::BrowseError;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleRequest {
    pub from: String,
    #[serde(default)]
    pub port: Option<u16>,
}

impl RuleRequest {
    pub fn rule(&self, own_port: u16) -> Result<GroupRule, BrowseError> {
        let from = AddressRange::parse(&self.from).map_err(BrowseError::BadSetting)?;
        let port = self.port.unwrap_or(own_port);
        (port == own_port)
            .then_some(GroupRule { from, port })
            .ok_or_else(|| Self::wrong_port(port, own_port))
    }

    fn wrong_port(port: u16, own_port: u16) -> BrowseError {
        BrowseError::BadSetting(format!(
            "apps reach Sluice on port {own_port} only, not on port {port}. A rule names the port of Sluice, not the port of the app"
        ))
    }
}
