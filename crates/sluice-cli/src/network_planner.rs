use serde_json::json;

use crate::{
    AddressList, CliError, NetworkReport, NetworkSource, Plan, ServerLink, Step, WantedNetwork,
};

pub struct NetworkPlanner {
    report: NetworkReport,
}

impl NetworkPlanner {
    pub const PATH: &'static str = "/api/settings/network";
    const NEW_FOLDERS: &'static str = "Everyone who comes in gets the folder of their new name. Folders under the old names stay, and nobody is moved";

    pub fn read(link: &ServerLink) -> Result<Self, CliError> {
        link.get(Self::PATH).map(|report| Self { report })
    }

    pub fn report(&self) -> &NetworkReport {
        &self.report
    }

    pub fn wanted(&self) -> Option<WantedNetwork> {
        let source = self.report.people_from.clone();
        source.map(|source| WantedNetwork {
            header: source.header,
            from: source.proxies,
        })
    }

    pub fn set(&self, wanted: &WantedNetwork) -> Result<Plan, CliError> {
        let source = NetworkSource {
            header: wanted.header.clone(),
            proxies: AddressList::checked(&wanted.from)?,
        };
        let same = self.report.people_from.as_ref() == Some(&source);
        let notes = self.warning(&source);
        Ok(Plan::when(!same, || {
            Step::save(
                String::from(Self::PATH),
                json!(source),
                format!(
                    "Name people by the header {}, only when it comes from {}",
                    source.header,
                    source.proxies.join(", ")
                ),
            )
        })
        .and(notes))
    }

    pub fn remove(&self) -> Plan {
        Plan::when(self.report.people_from.is_some(), || {
            Step::remove(
                String::from(Self::PATH),
                String::from("Stop naming people by a header"),
            )
        })
    }

    fn warning(&self, source: &NetworkSource) -> Plan {
        self.report
            .people_from
            .as_ref()
            .filter(|old| !old.header.eq_ignore_ascii_case(&source.header))
            .map(|_| Plan::note(String::from(Self::NEW_FOLDERS)))
            .unwrap_or_default()
    }
}
