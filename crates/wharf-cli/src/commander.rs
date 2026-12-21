use std::path::Path;

use serde_json::json;

use crate::{
    AppReport, CliError, DrivePlanner, DrivesCommand, GroupPlanner, GroupsCommand, KeyPlace,
    Lister, NetworkCommand, NetworkPlanner, Outcome, PeopleCommand, PeoplePlanner, Plan, Runner,
    ServerLink, Settings, SettingsPlanner, Size, Topic, WantedAccess, WantedGroup, WantedKey,
    WantedLimits, WantedNetwork,
};

pub struct Commander {
    link: ServerLink,
    dry_run: bool,
}

impl Commander {
    const NO_FOLDER: &'static str =
        "the file makes new security groups. Say where their keys go, with --keys and a folder";

    pub fn new(link: ServerLink, dry_run: bool) -> Self {
        Self { link, dry_run }
    }

    pub fn run(&self, topic: Topic) -> Result<Outcome, CliError> {
        match topic {
            Topic::Drives(command) => self.drives(command),
            Topic::People(command) => self.people(command),
            Topic::Limits { file_size } => self.limits(file_size),
            Topic::Network(command) => self.network(command),
            Topic::Groups(command) => self.groups(command),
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
            PeopleCommand::Remove { person } => planner.remove(&person),
        };
        self.change(&plan)
    }

    fn limits(&self, file_size: Option<Size>) -> Result<Outcome, CliError> {
        let planner = PeoplePlanner::read(&self.link)?;
        match file_size {
            None => Ok(Lister::limits(&planner.limits())),
            Some(_) => self.change(&planner.set_limits(&WantedLimits { file_size })),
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
        let report: AppReport = self.link.get(GroupPlanner::PATH)?;
        let planner = GroupPlanner::new(&report);
        match command {
            GroupsCommand::List => Ok(Lister::groups(&report)),
            GroupsCommand::Create {
                group,
                drive,
                allow,
                limits,
                key_file,
            } => {
                let wanted = WantedGroup {
                    name: group,
                    drive,
                    allow,
                    file_size: limits.file_size,
                    space: limits.space,
                };
                let place = key_file.map_or(KeyPlace::Shown, KeyPlace::NewFile);
                let plan = planner
                    .set(&wanted)?
                    .and(Self::known(&report, &wanted.name));
                self.runner(place).run(&plan)
            }
            GroupsCommand::Limits { group, limits } => {
                self.change(&planner.set_limits(&group, &limits)?)
            }
            GroupsCommand::NewKey { group, key_file } => {
                let place = key_file.map_or(KeyPlace::Shown, KeyPlace::File);
                self.runner(place).run(&planner.new_key(&group)?)
            }
            GroupsCommand::AddKey {
                group,
                key,
                prefix,
                read_only,
                key_file,
            } => {
                let wanted = WantedKey {
                    name: key,
                    prefix,
                    read_only,
                };
                let place = key_file.map_or(KeyPlace::Shown, KeyPlace::NewFile);
                self.runner(place).run(&planner.add_key(&group, &wanted)?)
            }
            GroupsCommand::RemoveKey { group, key } => {
                self.change(&planner.remove_key(&group, &key)?)
            }
            GroupsCommand::Remove { group } => self.change(&planner.remove(&group)),
        }
    }

    fn known(report: &AppReport, name: &str) -> Plan {
        let app = report.app(name);
        app.map(|_| {
            Plan::note(format!(
                "The security group {name} was there already, so it keeps its key. For a new key, use: wharf groups new-key {name}"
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
