use std::path::Path;

use serde_json::json;

use crate::{
    AppPlanner, AppReport, AppsCommand, CliError, DrivePlanner, DrivesCommand, GroupPlanner,
    GroupsCommand, KeyPlace, LimitsArgs, Lister, NetworkCommand, NetworkPlanner, Outcome,
    PeopleCommand, PeoplePlanner, Plan, Runner, ServerLink, Settings, SettingsPlanner, Topic,
    WantedAccess, WantedApp, WantedGroup, WantedLimits, WantedNetwork,
};

pub struct Commander {
    link: ServerLink,
    dry_run: bool,
}

impl Commander {
    const NO_FOLDER: &'static str =
        "the file adds new apps. Say where their keys go, with --keys and a folder";

    pub fn new(link: ServerLink, dry_run: bool) -> Self {
        Self { link, dry_run }
    }

    pub fn run(&self, topic: Topic) -> Result<Outcome, CliError> {
        match topic {
            Topic::Drives(command) => self.drives(command),
            Topic::People(command) => self.people(command),
            Topic::Limits(limits) => self.limits(limits),
            Topic::Network(command) => self.network(command),
            Topic::Groups(command) => self.groups(command),
            Topic::Apps(command) => self.apps(command),
            Topic::Show => self.show(),
            Topic::Apply { file, keys } => self.apply(&file, keys.as_deref()),
        }
    }

    fn drives(&self, command: DrivesCommand) -> Result<Outcome, CliError> {
        let planner = DrivePlanner::read(&self.link)?;
        let plan = match command {
            DrivesCommand::List => return Ok(Lister::drives(planner.drives())),
            DrivesCommand::Share { drive, read_only } => {
                planner.share(&drive, Self::access(read_only))?
            }
            DrivesCommand::Stop { drive } => planner.stop(&drive)?,
            DrivesCommand::Open { drive } => planner.open(&drive)?,
            DrivesCommand::Close { drive } => planner.close(&drive)?,
        };
        self.change(&plan)
    }

    fn access(read_only: bool) -> WantedAccess {
        match read_only {
            true => WantedAccess::ReadOnly,
            false => WantedAccess::ReadWrite,
        }
    }

    fn people(&self, command: PeopleCommand) -> Result<Outcome, CliError> {
        let planner = PeoplePlanner::read(&self.link)?;
        let plan = match command {
            PeopleCommand::List => return Ok(Lister::people(planner.people())),
            PeopleCommand::Admin { person, off } => planner.set_admin(&person, !off)?,
            PeopleCommand::Password {
                person,
                password_file,
            } => planner.set_password(&person, &password_file)?,
            PeopleCommand::Remove { person } => planner.remove(&person),
        };
        self.change(&plan)
    }

    fn limits(&self, limits: LimitsArgs) -> Result<Outcome, CliError> {
        let planner = PeoplePlanner::read(&self.link)?;
        let wanted = WantedLimits::from(limits);
        match wanted.file_size.is_none() && wanted.space.is_none() {
            true => Ok(Lister::limits(&planner.limits())),
            false => self.change(&planner.set_limits(&wanted)),
        }
    }

    fn network(&self, command: NetworkCommand) -> Result<Outcome, CliError> {
        let planner = NetworkPlanner::read(&self.link)?;
        let plan = match command {
            NetworkCommand::Show => return Ok(Lister::network(planner.report())),
            NetworkCommand::Set { header, from } => planner.set(&WantedNetwork { header, from })?,
            NetworkCommand::Remove => planner.remove(),
        };
        self.change(&plan)
    }

    fn groups(&self, command: GroupsCommand) -> Result<Outcome, CliError> {
        let report: AppReport = self.link.get(AppPlanner::PATH)?;
        let planner = GroupPlanner::new(&report);
        let plan = match command {
            GroupsCommand::List => return Ok(Lister::groups(&report)),
            GroupsCommand::Create { group, allow, port } => planner.set(&WantedGroup {
                name: group,
                allow,
                port,
            })?,
            GroupsCommand::Remove { group } => planner.remove(&group),
        };
        self.change(&plan)
    }

    fn apps(&self, command: AppsCommand) -> Result<Outcome, CliError> {
        let report: AppReport = self.link.get(AppPlanner::PATH)?;
        let planner = AppPlanner::new(&report);
        match command {
            AppsCommand::List => Ok(Lister::apps(&report)),
            AppsCommand::Add {
                app,
                drive,
                group,
                limits,
                key_file,
            } => {
                let wanted = WantedApp {
                    name: app,
                    drive,
                    groups: (!group.is_empty()).then_some(group),
                    file_size: limits.file_size,
                    space: limits.space,
                };
                let place = key_file.map_or(KeyPlace::Shown, KeyPlace::NewFile);
                let plan = planner
                    .set(&wanted)?
                    .and(Self::known(&report, &wanted.name));
                self.runner(place).run(&plan)
            }
            AppsCommand::Groups { app, group } => self.change(&planner.set_groups(&app, &group)?),
            AppsCommand::Limits { app, limits } => {
                self.change(&planner.set_limits(&app, &limits.into())?)
            }
            AppsCommand::NewKey { app, key_file } => {
                let place = key_file.map_or(KeyPlace::Shown, KeyPlace::File);
                self.runner(place).run(&planner.new_key(&app)?)
            }
            AppsCommand::Remove { app } => self.change(&planner.remove(&app)),
        }
    }

    fn known(report: &AppReport, name: &str) -> Plan {
        let app = report.app(name);
        app.map(|_| {
            Plan::note(format!(
                "The app {name} was there already, so it keeps its key. For a new key, use: sluice apps new-key {name}"
            ))
        })
        .unwrap_or_default()
    }

    fn show(&self) -> Result<Outcome, CliError> {
        let settings = SettingsPlanner::new(&self.link).show()?;
        let data = json!(settings);
        let text = serde_json::to_string_pretty(&settings).unwrap_or_default();
        Ok(Outcome::new(vec![text], data))
    }

    fn apply(&self, file: &Path, keys: Option<&Path>) -> Result<Outcome, CliError> {
        let settings = Settings::read(file)?;
        let plan = SettingsPlanner::new(&self.link).apply(&settings)?;
        let place = self.place_for(&plan, keys)?;
        self.runner(place).run(&plan)
    }

    fn place_for(&self, plan: &Plan, keys: Option<&Path>) -> Result<KeyPlace, CliError> {
        let needed = plan.makes_keys() && !self.dry_run;
        match (keys, needed) {
            (Some(folder), _) => Ok(KeyPlace::Folder(folder.to_path_buf())),
            (None, true) => Err(CliError::BadInput(String::from(Self::NO_FOLDER))),
            (None, false) => Ok(KeyPlace::Shown),
        }
    }

    fn change(&self, plan: &Plan) -> Result<Outcome, CliError> {
        self.runner(KeyPlace::Shown).run(plan)
    }

    fn runner(&self, place: KeyPlace) -> Runner<'_> {
        Runner::new(&self.link, self.dry_run, place)
    }
}
