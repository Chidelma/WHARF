use serde_json::json;

use crate::{AddressList, AppReport, CliError, Plan, Rule, ServerLink, Step, WantedGroup};

pub struct GroupPlanner<'a> {
    report: &'a AppReport,
}

impl<'a> GroupPlanner<'a> {
    pub fn new(report: &'a AppReport) -> Self {
        Self { report }
    }

    pub fn set(&self, wanted: &WantedGroup) -> Result<Plan, CliError> {
        let port = wanted.port.unwrap_or(self.report.port);
        let allowed = AddressList::checked(&wanted.allow)?;
        let says = format!(
            "Security group {}: allow {} to port {port}",
            wanted.name,
            allowed.join(", ")
        );
        let rules: Vec<Rule> = allowed
            .into_iter()
            .map(|from| Rule { from, port })
            .collect();
        let known = self.report.group(&wanted.name);
        let same = known.is_some_and(|group| group.rules == rules);
        Ok(Plan::when(!same, || {
            Step::save(Self::path(&wanted.name), json!({ "rules": rules }), says)
        }))
    }

    pub fn remove(&self, name: &str) -> Plan {
        match self.report.group(name) {
            Some(_) => Plan::of(Step::remove(
                Self::path(name),
                format!("Remove the security group {name}"),
            )),
            None => Plan::note(format!("There is no security group {name}.")),
        }
    }

    fn path(name: &str) -> String {
        format!("/api/settings/groups/{}", ServerLink::part(name))
    }
}
