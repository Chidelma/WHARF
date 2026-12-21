use serde_json::json;
use wharf_accounts::AppName;

use crate::{
    AddressList, App, AppReport, CliError, Drive, DrivePlanner, LimitsArgs, Plan, ServerLink, Size,
    Step, WantedGroup, WantedKey,
};

pub struct GroupPlanner<'a> {
    report: &'a AppReport,
    drives: Vec<Drive>,
}

impl<'a> GroupPlanner<'a> {
    pub const PATH: &'static str = "/api/settings/apps";
    const NOBODY: &'static str = "no address yet, so every request is refused";

    pub fn new(report: &'a AppReport) -> Self {
        Self {
            report,
            drives: report.drives.clone(),
        }
    }

    pub fn expecting(self, drives: Vec<Drive>) -> Self {
        Self { drives, ..self }
    }

    pub fn set(&self, wanted: &WantedGroup) -> Result<Plan, CliError> {
        let allow = AddressList::checked(&wanted.allow)?;
        match self.report.app(&wanted.name) {
            Some(app) => self.change(app, wanted, allow),
            None => self.add(wanted, allow),
        }
    }

    pub fn set_limits(&self, name: &str, wanted: &LimitsArgs) -> Result<Plan, CliError> {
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

    pub fn add_key(&self, name: &str, wanted: &WantedKey) -> Result<Plan, CliError> {
        let app = self.app(name)?;
        let key =
            AppName::check(&wanted.name).map_err(|error| CliError::BadInput(error.to_string()))?;
        Ok(Self::new_key_plan(app, &key, wanted))
    }

    pub fn remove_key(&self, name: &str, key: &str) -> Result<Plan, CliError> {
        let app = self.app(name)?;
        Ok(Self::removed_key_plan(app, key))
    }

    fn new_key_plan(app: &App, key: &str, wanted: &WantedKey) -> Plan {
        match app.keys.iter().any(|known| known.name == key) {
            true => Plan::note(format!(
                "The security group {} has a key {key} already, so it stays. For a new one, use: wharf groups remove-key {} {key}, then add it again",
                app.name, app.name
            )),
            false => Plan::of(Step::make_key(
                Self::path(&app.name, "/keys"),
                json!({ "name": key, "prefix": wanted.prefix, "read_only": wanted.read_only }),
                format!("Make the key {key} for the security group {}", app.name),
            )),
        }
    }

    fn removed_key_plan(app: &App, key: &str) -> Plan {
        match app.keys.iter().any(|known| known.name == key) {
            true => Plan::of(Step::remove(
                Self::path(&app.name, &format!("/keys/{}", ServerLink::part(key))),
                format!(
                    "Remove the key {key} of the security group {}. It stops working",
                    app.name
                ),
            )),
            false => Plan::note(format!("The security group {} has no key {key}.", app.name)),
        }
    }

    pub fn remove(&self, name: &str) -> Plan {
        match self.report.app(name) {
            Some(_) => Plan::of(Step::remove(
                Self::path(name, ""),
                format!("Remove the security group {name}. Its files stay"),
            )),
            None => Plan::note(format!("There is no security group {name}.")),
        }
    }

    fn not_for_apps(error: CliError) -> CliError {
        match error {
            CliError::NotFound(text) => CliError::NotFound(format!(
                "{text}. Apps can use a shared drive that Wharf can change and that is not open for people: a drive is for people or for apps, not both"
            )),
            other => other,
        }
    }

    fn add(&self, wanted: &WantedGroup, allow: Vec<String>) -> Result<Plan, CliError> {
        let name =
            AppName::check(&wanted.name).map_err(|error| CliError::BadInput(error.to_string()))?;
        let drive = DrivePlanner::find(&self.drives, &wanted.drive).map_err(Self::not_for_apps)?;
        let says = format!(
            "Make the security group {name} on the drive {}: allow {}",
            drive.name,
            Self::shown(&allow)
        );
        let body = json!({ "name": name, "drive": drive.id, "allow": allow });
        let fresh = App {
            name,
            drive: drive.id.clone(),
            drive_name: drive.name.clone(),
            allow,
            refused: None,
            file_bytes: None,
            space_bytes: None,
            keys: Vec::new(),
        };
        let step = Step::make_key(String::from(Self::PATH), body, says);
        Ok(Plan::of(step).and(Self::limits(&fresh, &Self::limits_of(wanted))))
    }

    fn change(
        &self,
        app: &App,
        wanted: &WantedGroup,
        allow: Vec<String>,
    ) -> Result<Plan, CliError> {
        self.check_drive(app, wanted)?;
        Ok(Self::addresses(app, allow).and(Self::limits(app, &Self::limits_of(wanted))))
    }

    fn check_drive(&self, app: &App, wanted: &WantedGroup) -> Result<(), CliError> {
        let found = DrivePlanner::find(&self.drives, &wanted.drive);
        let same = found.is_ok_and(|drive| drive.id == app.drive);
        (same || app.drive_name == wanted.drive)
            .then_some(())
            .ok_or_else(|| {
                CliError::Refused(format!(
                    "the security group {} is on the drive {}, and a group cannot move to another drive",
                    app.name, app.drive_name
                ))
            })
    }

    fn limits_of(wanted: &WantedGroup) -> LimitsArgs {
        LimitsArgs {
            file_size: wanted.file_size,
            space: wanted.space,
        }
    }

    fn addresses(app: &App, allow: Vec<String>) -> Plan {
        let mut now = app.allow.clone();
        let mut next = allow;
        now.sort();
        next.sort();
        next.dedup();
        Plan::when(now != next, || {
            let says = format!("Security group {}: allow {}", app.name, Self::shown(&next));
            Step::save(
                Self::path(&app.name, "/allow"),
                json!({ "allow": next }),
                says,
            )
        })
    }

    fn shown(allow: &[String]) -> String {
        match allow.is_empty() {
            true => String::from(Self::NOBODY),
            false => allow.join(", "),
        }
    }

    fn limits(app: &App, wanted: &LimitsArgs) -> Plan {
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

    fn app(&self, name: &str) -> Result<&App, CliError> {
        self.report
            .app(name)
            .ok_or_else(|| CliError::NotFound(format!("there is no security group \"{name}\"")))
    }

    fn path(name: &str, ending: &str) -> String {
        format!("{}/{}{ending}", Self::PATH, ServerLink::part(name))
    }
}
