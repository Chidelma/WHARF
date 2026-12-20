use crate::{
    AppPlanner, AppReport, CliError, Drive, DrivePlanner, GroupPlanner, NetworkPlanner,
    PeoplePlanner, Plan, ServerLink, Settings, Size, WantedAccess, WantedApp, WantedDrive,
    WantedGroup,
};

pub struct SettingsPlanner<'a> {
    link: &'a ServerLink,
}

impl<'a> SettingsPlanner<'a> {
    pub fn new(link: &'a ServerLink) -> Self {
        Self { link }
    }

    pub fn apply(&self, settings: &Settings) -> Result<Plan, CliError> {
        Ok(self
            .drives(settings)?
            .and(self.limits(settings)?)
            .and(self.network(settings)?)
            .and(self.apps(settings)?))
    }

    pub fn show(&self) -> Result<Settings, CliError> {
        let report: AppReport = self.link.get(AppPlanner::PATH)?;
        Ok(Settings {
            drives: Self::shown_drives(&DrivePlanner::read(self.link)?),
            limits: Some(PeoplePlanner::read(self.link)?.limits()),
            network: NetworkPlanner::read(self.link)?.wanted(),
            groups: Self::shown_groups(&report),
            apps: Self::shown_apps(&report),
        })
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

    fn apps(&self, settings: &Settings) -> Result<Plan, CliError> {
        match settings.groups.is_empty() && settings.apps.is_empty() {
            true => Ok(Plan::default()),
            false => self.groups_and_apps(settings),
        }
    }

    fn groups_and_apps(&self, settings: &Settings) -> Result<Plan, CliError> {
        let report: AppReport = self.link.get(AppPlanner::PATH)?;
        let groups = GroupPlanner::new(&report);
        let plan = settings
            .groups
            .iter()
            .try_fold(Plan::default(), |plan, group| {
                groups.set(group).map(|more| plan.and(more))
            })?;
        let names = settings.groups.iter().map(|group| group.name.clone());
        let drives = self.drives_for_apps(settings, &report)?;
        let apps = AppPlanner::new(&report).expecting(drives, names.collect());
        settings
            .apps
            .iter()
            .try_fold(plan, |plan, app| apps.set(app).map(|more| plan.and(more)))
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
        let groups = report.groups.iter();
        groups
            .map(|group| WantedGroup {
                name: group.name.clone(),
                allow: group.rules.iter().map(|rule| rule.from.clone()).collect(),
                port: None,
            })
            .collect()
    }

    fn shown_apps(report: &AppReport) -> Vec<WantedApp> {
        let apps = report.apps.iter();
        apps.map(|app| WantedApp {
            name: app.name.clone(),
            drive: app.drive_name.clone(),
            groups: Some(app.groups.clone()),
            file_size: Some(Size(app.file_bytes)),
            space: Some(Size(app.space_bytes)),
        })
        .collect()
    }
}
