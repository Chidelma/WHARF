use std::fs;
use std::path::PathBuf;

use serde_json::json;
use sluice_server::{CommandLine, ServerError, ServerProgram, StopSignal};
use tempfile::TempDir;

struct Fixture {
    drive: TempDir,
    settings: TempDir,
}

impl Fixture {
    const ACCESS_KEY: &'static str = "SLTESTKEYTESTKEYTEST";
    const SECRET_KEY: &'static str = "a-secret-for-the-tests";

    fn new() -> Self {
        Self {
            drive: TempDir::new().unwrap(),
            settings: TempDir::new().unwrap(),
        }
    }

    fn open_for_people(&self) {
        let config = json!({ "people": { "drives": [self.drive.path()] } });
        fs::write(self.config(), config.to_string()).unwrap();
    }

    fn add_group(&self) {
        let app = json!({
            "name": "photos", "drive": self.drive.path(), "access_key": Self::ACCESS_KEY,
            "allow": ["127.0.0.1"], "secret_key": Self::SECRET_KEY
        });
        let book = json!({ "apps": [app] });
        fs::write(self.settings.path().join("apps.json"), book.to_string()).unwrap();
    }

    fn config(&self) -> PathBuf {
        self.settings.path().join("server.json")
    }

    fn start(&self) -> Result<(), ServerError> {
        let line = CommandLine {
            listen: Some("127.0.0.1:0".parse().unwrap()),
            s3_listen: Some("127.0.0.1:0".parse().unwrap()),
            web: self.settings.path().to_path_buf(),
            hosts: Vec::new(),
            config: Some(self.config()),
        };
        ServerProgram::serve(line, StopSignal::new())
    }
}

#[test]
fn a_drive_for_people_and_for_apps_stops_the_start() {
    let fixture = Fixture::new();
    fixture.open_for_people();
    fixture.add_group();
    let error = fixture.start().unwrap_err().to_string();
    assert!(error.contains("the security group photos"));
    assert!(error.contains("for people or for apps, not both"));
}
