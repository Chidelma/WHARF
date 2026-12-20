use serde_json::json;

use crate::{CliError, Drive, Plan, ServerLink, Step, WantedAccess, WantedDrive};

pub struct DrivePlanner {
    drives: Vec<Drive>,
}

impl DrivePlanner {
    pub const PATH: &'static str = "/api/drives";

    pub fn read(link: &ServerLink) -> Result<Self, CliError> {
        let drives: Vec<Drive> = link.get(Self::PATH)?;
        Ok(Self {
            drives: drives
                .into_iter()
                .filter(|drive| drive.place.is_null())
                .collect(),
        })
    }

    pub fn drives(&self) -> &[Drive] {
        &self.drives
    }

    pub fn find<'a>(drives: &'a [Drive], name: &str) -> Result<&'a Drive, CliError> {
        let mut found = drives
            .iter()
            .filter(|drive| drive.name == name || drive.id == name);
        let first = found.next().ok_or_else(|| {
            let names: Vec<&str> = drives.iter().map(|drive| drive.name.as_str()).collect();
            CliError::NotFound(format!(
                "there is no drive \"{name}\" here. The drives are: {}",
                names.join(", ")
            ))
        })?;
        match found.find(|other| other.id != first.id) {
            Some(_) => Err(CliError::BadInput(format!(
                "two drives have the name {name}. Use the id of the drive instead"
            ))),
            None => Ok(first),
        }
    }

    pub fn set(&self, wanted: &WantedDrive) -> Result<Plan, CliError> {
        Self::check(wanted)?;
        let drive = Self::find(&self.drives, &wanted.name)?;
        let people = match wanted.open {
            true => self.open(&wanted.name)?,
            false => self.close(&wanted.name)?,
        };
        Ok(Self::sharing(drive, wanted).and(people))
    }

    pub fn share(&self, name: &str, access: WantedAccess) -> Result<Plan, CliError> {
        let drive = Self::find(&self.drives, name)?;
        Ok(Self::sharing(
            drive,
            &WantedDrive {
                name: name.to_string(),
                access,
                open: drive.open,
            },
        ))
    }

    pub fn stop(&self, name: &str) -> Result<Plan, CliError> {
        let drive = Self::find(&self.drives, name)?;
        Ok(Plan::when(drive.shared, || {
            let says = format!("Stop sharing the drive {}", drive.name);
            Step::remove(Self::sharing_path(drive), says)
        }))
    }

    pub fn open(&self, name: &str) -> Result<Plan, CliError> {
        let drive = Self::find(&self.drives, name)?;
        let says = format!("Open the drive {} for people", drive.name);
        Ok(Plan::when(!drive.open, || Self::people(drive, true, says)))
    }

    pub fn close(&self, name: &str) -> Result<Plan, CliError> {
        let drive = Self::find(&self.drives, name)?;
        let says = format!("Close the drive {} for people", drive.name);
        Ok(Plan::when(drive.open, || Self::people(drive, false, says)))
    }

    fn check(wanted: &WantedDrive) -> Result<(), CliError> {
        let clash = wanted.open && wanted.access == WantedAccess::ReadOnly;
        (!clash).then_some(()).ok_or_else(|| {
            CliError::BadInput(format!(
                "the drive {} cannot be open for people and read-only",
                wanted.name
            ))
        })
    }

    fn sharing(drive: &Drive, wanted: &WantedDrive) -> Plan {
        let writable = wanted.access == WantedAccess::ReadWrite;
        let same = drive.shared && drive.writable == writable;
        Plan::when(!same, || {
            let way = if writable { "read-write" } else { "read-only" };
            Step::save(
                Self::sharing_path(drive),
                json!({ "access": wanted.access }),
                format!("Share the drive {} {way}", drive.name),
            )
        })
    }

    fn sharing_path(drive: &Drive) -> String {
        format!("{}/{}/share", Self::PATH, ServerLink::part(&drive.id))
    }

    fn people(drive: &Drive, open: bool, says: String) -> Step {
        let path = format!("/api/settings/drives/{}", ServerLink::part(&drive.id));
        Step::save(path, json!({ "open": open }), says)
    }
}
