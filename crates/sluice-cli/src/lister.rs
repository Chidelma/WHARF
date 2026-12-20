use serde_json::{Value, json};

use crate::{AppReport, Drive, NetworkReport, Outcome, Person, RefusedVisit, Size, WantedLimits};

pub struct Lister;

impl Lister {
    const NOTHING: &'static str = "none";

    pub fn drives(drives: &[Drive]) -> Outcome {
        let rows = drives.iter().map(|drive| {
            let state = match (drive.shared, drive.writable) {
                (false, _) => "not shared",
                (true, true) => "shared read-write",
                (true, false) => "shared read-only",
            };
            let people = if drive.open { ", open for people" } else { "" };
            format!("{}: {state}{people} (id {})", drive.name, drive.id)
        });
        let data = drives.iter().map(|drive| {
            json!({ "id": drive.id, "name": drive.name, "shared": drive.shared,
                "writable": drive.writable, "open": drive.open })
        });
        Self::page(rows.collect(), data.collect())
    }

    pub fn people(people: &[Person]) -> Outcome {
        let rows = people.iter().map(|person| {
            let role = if person.admin { "admin" } else { "person" };
            let way = match person.network {
                true => "named by the network",
                false => "signs in with a password",
            };
            format!("{}: {role}, {way}", person.name)
        });
        let data = people.iter().map(|person| {
            json!({ "name": person.name, "admin": person.admin, "network": person.network })
        });
        Self::page(rows.collect(), data.collect())
    }

    pub fn limits(limits: &WantedLimits) -> Outcome {
        let file = limits.file_size.unwrap_or(Size(None));
        let space = limits.space.unwrap_or(Size(None));
        let lines = vec![
            format!("Largest file: {file}"),
            format!("Space for each person: {space}"),
        ];
        Outcome::new(lines, json!(limits))
    }

    pub fn groups(report: &AppReport) -> Outcome {
        let rows = report.groups.iter().map(|group| {
            let from: Vec<&str> = group.rules.iter().map(|rule| rule.from.as_str()).collect();
            format!(
                "{}: allows {} to port {}, used by {}",
                group.name,
                Self::list(&from),
                report.port,
                Self::list(&group.apps)
            )
        });
        let data = report
            .groups
            .iter()
            .map(|group| json!({ "name": group.name, "rules": group.rules, "apps": group.apps }));
        Self::page(rows.collect(), data.collect())
    }

    pub fn apps(report: &AppReport) -> Outcome {
        let rows = report.apps.iter().map(|app| {
            let refused = app.refused.as_ref();
            format!(
                "{}: drive {}, security groups {}, largest file {}, space {}{}",
                app.name,
                app.drive_name,
                Self::list(&app.groups),
                Size(app.file_bytes),
                Size(app.space_bytes),
                refused.map_or_else(String::new, Self::refusal)
            )
        });
        let data = report.apps.iter().map(|app| {
            json!({ "name": app.name, "drive": app.drive_name, "groups": app.groups,
                "file_size": Size(app.file_bytes), "space": Size(app.space_bytes),
                "endpoint": report.address,
                "refused_address": app.refused.as_ref().map(|refused| &refused.address) })
        });
        Self::page(rows.collect(), data.collect())
    }

    pub fn network(report: &NetworkReport) -> Outcome {
        let setting = report.people_from.as_ref().map_or_else(
            || String::from("People are not named by the network."),
            |source| {
                format!(
                    "People are named by the header {}, when it comes from {}.",
                    source.header,
                    source.proxies.join(", ")
                )
            },
        );
        let mut lines = vec![setting];
        match &report.last_visit {
            Some(visit) => {
                lines.push(format!(
                    "The last visit that carried headers of a network came from {}:",
                    visit.address
                ));
                let headers = visit.headers.iter();
                lines.extend(headers.map(|seen| format!("  {}: {}", seen.name, seen.value)));
            }
            None => lines.push(String::from(
                "No visit came through a network yet. Open the web page through the VPN once, and run this again.",
            )),
        }
        let visit = report.last_visit.as_ref().map(|visit| {
            let headers = visit.headers.iter();
            let headers: Vec<Value> = headers
                .map(|seen| json!({ "name": seen.name, "value": seen.value }))
                .collect();
            json!({ "address": visit.address, "headers": headers })
        });
        let data = json!({ "people_from": report.people_from, "last_visit": visit });
        Outcome::new(lines, data)
    }

    fn refusal(refused: &RefusedVisit) -> String {
        format!(", refused {}", refused.address)
    }

    fn list<T: AsRef<str>>(names: &[T]) -> String {
        let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
        match names.is_empty() {
            true => String::from(Self::NOTHING),
            false => names.join(", "),
        }
    }

    fn page(rows: Vec<String>, data: Vec<Value>) -> Outcome {
        let lines = match rows.is_empty() {
            true => vec![String::from(Self::NOTHING)],
            false => rows,
        };
        Outcome::new(lines, Value::Array(data))
    }
}
