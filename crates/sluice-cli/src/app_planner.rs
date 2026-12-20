use serde_json::json;
use sluice_accounts::AppName;

use crate::{
    App, AppReport, CliError, Drive, DrivePlanner, Plan, ServerLink, Size, Step, WantedApp,
    WantedLimits,
};

pub struct AppPlanner<'a> {
    report: &'a AppReport,
    drives: Vec<Drive>,
    new_groups: Vec<String>,
}

impl<'a> AppPlanner<'a> {
    pub const PATH: &'static str = "/api/settings/apps";

    pub fn new(report: &'a AppReport) -> Self {
        Self {
            report,
            drives: report.drives.clone(),
            new_groups: Vec::new(),
        }
    }

    pub fn expecting(self, drives: Vec<Drive>, new_groups: Vec<String>) -> Self {
        Self {
            drives,
            new_groups,
            ..self
        }
    }

    pub fn set(&self, wanted: &WantedApp) -> Result<Plan, CliError> {
        self.check_groups(wanted.groups.as_deref().unwrap_or_default())?;
        match self.report.app(&wanted.name) {
            Some(app) => self.change(app, wanted),
            None => self.add(wanted),
        }
    }

    pub fn set_groups(&self, name: &str, groups: &[String]) -> Result<Plan, CliError> {
        self.check_groups(groups)?;
        self.app(name).map(|app| Self::groups(app, groups))
    }

    pub fn set_limits(&self, name: &str, wanted: &WantedLimits) -> Result<Plan, CliError> {
        self.app(name).map(|app| Self::limits(app, wanted))
    }

    pub fn new_key(&self, name: &str) -> Result<Plan, CliError> {
        let app = self.app(name)?;
        Ok(Plan::of(Step::make_key(
            Self::path(&app.name, "/key"),
            json!({}),
            format!("Make a new key for {name}. The old key stops working"),
        )))
    }

    pub fn remove(&self, name: &str) -> Plan {
        match self.report.app(name) {
            Some(_) => Plan::of(Step::remove(
                Self::path(name, ""),
                format!("Remove the app {name}. Its files stay"),
            )),
            None => Plan::note(format!("There is no app {name}.")),
        }
    }

    fn add(&self, wanted: &WantedApp) -> Result<Plan, CliError> {
        let name =
            AppName::check(&wanted.name).map_err(|error| CliError::BadInput(error.to_string()))?;
        let drive = DrivePlanner::find(&self.drives, &wanted.drive)?;
        let groups = wanted.groups.clone().unwrap_or_default();
        let shown = match groups.is_empty() {
            true => String::from("no security group, so every request is refused"),
            false => format!("security groups {}", groups.join(", ")),
        };
        let says = format!("Add the app {name} on the drive {}, {shown}", drive.name);
        let body = json!({ "name": name, "drive": drive.id, "groups": groups });
        let fresh = App {
            name,
            drive: drive.id.clone(),
            drive_name: drive.name.clone(),
            groups,
            refused: None,
            file_bytes: None,
            space_bytes: None,
        };
        let step = Step::make_key(String::from(Self::PATH), body, says);
        Ok(Plan::of(step).and(Self::limits(&fresh, &Self::limits_of(wanted))))
    }

    fn change(&self, app: &App, wanted: &WantedApp) -> Result<Plan, CliError> {
        self.check_drive(app, wanted)?;
        let groups = wanted.groups.as_ref().unwrap_or(&app.groups);
        Ok(Self::groups(app, groups).and(Self::limits(app, &Self::limits_of(wanted))))
    }

    fn check_drive(&self, app: &App, wanted: &WantedApp) -> Result<(), CliError> {
        let found = DrivePlanner::find(&self.drives, &wanted.drive);
        let same = found.is_ok_and(|drive| drive.id == app.drive);
        (same || app.drive_name == wanted.drive)
            .then_some(())
            .ok_or_else(|| {
                CliError::Refused(format!(
                    "the app {} is on the drive {}, and an app cannot move to another drive",
                    app.name, app.drive_name
                ))
            })
    }

    fn limits_of(wanted: &WantedApp) -> WantedLimits {
        WantedLimits {
            file_size: wanted.file_size,
            space: wanted.space,
        }
    }

    fn groups(app: &App, groups: &[String]) -> Plan {
        let mut now = app.groups.clone();
        let mut next = groups.to_vec();
        now.sort();
        next.sort();
        next.dedup();
        Plan::when(now != next, || {
            let says = match next.is_empty() {
                true => format!(
                    "{} has no security group, so every request is refused",
                    app.name
                ),
                false => format!("Security groups of {}: {}", app.name, next.join(", ")),
            };
            Step::save(
                Self::path(&app.name, "/groups"),
                json!({ "groups": next }),
                says,
            )
        })
    }

    fn limits(app: &App, wanted: &WantedLimits) -> Plan {
        let file = wanted.file_size.unwrap_or(Size(app.file_bytes));
        let space = wanted.space.unwrap_or(Size(app.space_bytes));
        let same = (file.0, space.0) == (app.file_bytes, app.space_bytes);
        Plan::when(!same, || {
            Step::save(
                Self::path(&app.name, "/limits"),
                json!({ "file_bytes": file.0, "space_bytes": space.0 }),
                format!("Limits of {}: largest file {file}, space {space}", app.name),
            )
        })
    }

    fn check_groups(&self, groups: &[String]) -> Result<(), CliError> {
        let unknown = groups
            .iter()
            .find(|name| self.report.group(name).is_none() && !self.new_groups.contains(name));
        match unknown {
            Some(name) => Err(CliError::NotFound(format!(
                "there is no security group \"{name}\". Make it first with: sluice groups create {name} --allow <address>"
            ))),
            None => Ok(()),
        }
    }

    fn app(&self, name: &str) -> Result<&App, CliError> {
        self.report
            .app(name)
            .ok_or_else(|| CliError::NotFound(format!("there is no app \"{name}\"")))
    }

    fn path(name: &str, ending: &str) -> String {
        format!("{}/{}{ending}", Self::PATH, ServerLink::part(name))
    }
}
