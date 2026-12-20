use crate::{
    AppReport, CliError, Drive, DrivePlanner, GroupPlanner, NetworkPlanner, PeoplePlanner, Plan,
    ServerLink, Settings, Size, WantedAccess, WantedDrive, WantedGroup,
};

pub struct SettingsPlanner<'a> {
    link: &'a ServerLink,
}

impl<'a> SettingsPlanner<'a> {
    pub fn new(link: &'a ServerLink) -> Self {
        Self { link }
    }

    pub fn apply(&self, settings: &Settings) -> Result<Plan, CliError> {
        Self::check_one_use(settings)?;
        Ok(self
            .drives(settings)?
            .and(self.limits(settings)?)
            .and(self.network(settings)?)
            .and(self.groups(settings)?))
    }

    pub fn show(&self) -> Result<Settings, CliError> {
        let report: AppReport = self.link.get(GroupPlanner::PATH)?;
        Ok(Settings {
            drives: Self::shown_drives(&DrivePlanner::read(self.link)?),
            limits: Some(PeoplePlanner::read(self.link)?.limits()),
            network: NetworkPlanner::read(self.link)?.wanted(),
            groups: Self::shown_groups(&report),
        })
    }

    fn check_one_use(settings: &Settings) -> Result<(), CliError> {
        Self::mixed(settings).map_or(Ok(()), |(drive, group)| {
            Err(CliError::BadInput(format!(
                "the drive {drive} is open for people and the group {group} uses it. A drive is for people or for apps, not both"
            )))
        })
    }

    fn mixed(settings: &Settings) -> Option<(String, String)> {
        let open: Vec<&str> = settings
            .drives
            .iter()
            .filter(|drive| drive.open)
            .map(|drive| drive.name.as_str())
            .collect();
        let groups = settings.groups.iter();
        groups
            .filter(|group| open.contains(&group.drive.as_str()))
            .map(|group| (group.drive.clone(), group.name.clone()))
            .next()
    }

    fn drives(&self, settings: &Settings) -> Result<Plan, CliError> {
        match settings.drives.is_empty() {
            true => Ok(Plan::default()),
            false => Self::joined(&settings.drives, &DrivePlanner::read(self.link)?),
        }
    }

    fn joined(wanted: &[WantedDrive], planner: &DrivePlanner) -> Result<Plan, CliError> {
        wanted.iter().try_fold(Plan::default(), |plan, drive| {
            planner.set(drive).map(|more| plan.and(more))
        })
    }

    fn limits(&self, settings: &Settings) -> Result<Plan, CliError> {
        match &settings.limits {
            Some(limits) => Ok(PeoplePlanner::read(self.link)?.set_limits(limits)),
            None => Ok(Plan::default()),
        }
    }

    fn network(&self, settings: &Settings) -> Result<Plan, CliError> {
        match &settings.network {
            Some(network) => NetworkPlanner::read(self.link)?.set(network),
            None => Ok(Plan::default()),
        }
    }

    fn groups(&self, settings: &Settings) -> Result<Plan, CliError> {
        match settings.groups.is_empty() {
            true => Ok(Plan::default()),
            false => self.all_groups(settings),
        }
    }

    fn all_groups(&self, settings: &Settings) -> Result<Plan, CliError> {
        let report: AppReport = self.link.get(GroupPlanner::PATH)?;
        let drives = self.drives_for_apps(settings, &report)?;
        let planner = GroupPlanner::new(&report).expecting(drives);
        settings
            .groups
            .iter()
            .try_fold(Plan::default(), |plan, group| {
                planner.set(group).map(|more| plan.and(more))
            })
    }

    fn drives_for_apps(
        &self,
        settings: &Settings,
        report: &AppReport,
    ) -> Result<Vec<Drive>, CliError> {
        match settings.drives.is_empty() {
            true => Ok(report.drives.clone()),
            false => DrivePlanner::read(self.link)
                .map(|planner| [planner.drives(), &report.drives].concat()),
        }
    }

    fn shown_drives(planner: &DrivePlanner) -> Vec<WantedDrive> {
        let shared = planner.drives().iter().filter(|drive| drive.shared);
        shared
            .map(|drive| WantedDrive {
                name: drive.name.clone(),
                open: drive.open,
                access: match drive.writable {
                    true => WantedAccess::ReadWrite,
                    false => WantedAccess::ReadOnly,
                },
            })
            .collect()
    }

    fn shown_groups(report: &AppReport) -> Vec<WantedGroup> {
        let apps = report.apps.iter();
        apps.map(|app| WantedGroup {
            name: app.name.clone(),
            drive: app.drive_name.clone(),
            allow: app.allow.clone(),
            file_size: Some(Size(app.file_bytes)),
            space: Some(Size(app.space_bytes)),
        })
        .collect()
    }
}
