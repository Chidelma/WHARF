use serde::Deserialize;
use sluice_accounts::AddressRange;

use crate::{BrowseError, PeopleSource};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkRequest {
    pub header: String,
    pub proxies: Vec<String>,
}

impl NetworkRequest {
    pub fn source(self) -> Result<PeopleSource, BrowseError> {
        let proxies = self.proxies.iter();
        let proxies = proxies
            .map(|proxy| AddressRange::parse(proxy))
            .collect::<Result<_, _>>()
            .map_err(BrowseError::BadSetting)?;
        let source = PeopleSource {
            header: self.header,
            proxies,
        };
        source
            .check()
            .map_err(|error| BrowseError::BadSetting(error.to_string()))?;
        Ok(source)
    }
}
