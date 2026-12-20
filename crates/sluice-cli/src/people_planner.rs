use std::path::Path;

use serde_json::json;

use crate::{CliError, PeopleReport, Person, Plan, ServerLink, Size, Step, WantedLimits};

pub struct PeoplePlanner {
    report: PeopleReport,
}

impl PeoplePlanner {
    const PATH: &'static str = "/api/settings";

    pub fn read(link: &ServerLink) -> Result<Self, CliError> {
        link.get(Self::PATH).map(|report| Self { report })
    }

    pub fn people(&self) -> &[Person] {
        &self.report.people
    }

    pub fn limits(&self) -> WantedLimits {
        WantedLimits {
            file_size: Some(Size(self.report.limits.file_bytes)),
            space: Some(Size(self.report.limits.person_bytes)),
        }
    }

    pub fn set_limits(&self, wanted: &WantedLimits) -> Plan {
        let now = self.limits();
        let file = wanted.file_size.or(now.file_size).unwrap_or(Size(None));
        let space = wanted.space.or(now.space).unwrap_or(Size(None));
        let same = Some(file) == now.file_size && Some(space) == now.space;
        Plan::when(!same, || {
            Step::save(
                format!("{}/limits", Self::PATH),
                json!({ "file_bytes": file.0, "person_bytes": space.0 }),
                format!("Limits for every person: largest file {file}, space {space}"),
            )
        })
    }

    pub fn set_admin(&self, name: &str, admin: bool) -> Result<Plan, CliError> {
        let person = self.person(name)?;
        Ok(Plan::when(person.admin != admin, || {
            let says = match admin {
                true => format!("Make {name} an admin"),
                false => format!("{name} is not an admin any more"),
            };
            Step::save(
                Self::path(person, "/admin"),
                json!({ "admin": admin }),
                says,
            )
        }))
    }

    pub fn set_password(&self, name: &str, file: &Path) -> Result<Plan, CliError> {
        let person = self.person(name)?;
        let password = std::fs::read_to_string(file).map_err(|error| {
            CliError::BadInput(format!("{} cannot be read: {error}", file.display()))
        })?;
        Ok(Plan::of(Step::save(
            Self::path(person, "/password"),
            json!({ "password": password.trim_end_matches(['\r', '\n']) }),
            format!("Give {name} a new password"),
        )))
    }

    pub fn remove(&self, name: &str) -> Plan {
        match self.person(name) {
            Ok(person) => Plan::of(Step::remove(
                Self::path(person, ""),
                format!("Remove the account {name}. The files stay"),
            )),
            Err(error) => Plan::note(error.to_string()),
        }
    }

    fn person(&self, name: &str) -> Result<&Person, CliError> {
        self.people()
            .iter()
            .find(|person| person.name == name)
            .ok_or_else(|| CliError::NotFound(format!("there is no person \"{name}\"")))
    }

    fn path(person: &Person, ending: &str) -> String {
        let id = ServerLink::part(&person.id);
        format!("{}/people/{id}{ending}", Self::PATH)
    }
}
