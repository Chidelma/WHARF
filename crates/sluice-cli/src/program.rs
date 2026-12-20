use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;
use serde_json::json;

use crate::{CliError, CommandLine, Commander, Outcome, ServerLink};

pub struct Program;

impl Program {
    const KEY: &'static str = "SLUICE_KEY";

    pub fn start() -> ExitCode {
        let line = CommandLine::parse();
        let json = line.json;
        Self::finish(Self::run(line, env::var(Self::KEY).ok()), json)
    }

    pub fn run(line: CommandLine, key: Option<String>) -> Result<Outcome, CliError> {
        let key = Self::key_of(line.admin_key_file.as_deref(), key)?;
        let link = ServerLink::new(&line.server, key);
        Commander::new(link, line.dry_run).run(line.topic)
    }

    fn key_of(file: Option<&Path>, key: Option<String>) -> Result<Option<String>, CliError> {
        let text = match file {
            Some(file) => Some(Self::read(file)?),
            None => key,
        };
        Ok(text
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty()))
    }

    fn read(file: &Path) -> Result<String, CliError> {
        fs::read_to_string(file).map_err(|error| {
            CliError::BadInput(format!(
                "the file {} cannot be read: {error}. Run the command as the user that runs Sluice",
                file.display()
            ))
        })
    }

    fn finish(result: Result<Outcome, CliError>, json: bool) -> ExitCode {
        match result {
            Ok(outcome) => Self::shown(&outcome, json),
            Err(error) => Self::failure(&error, json),
        }
    }

    fn shown(outcome: &Outcome, json: bool) -> ExitCode {
        Self::print(outcome, json);
        match &outcome.failure {
            Some(error) => Self::failure(error, json),
            None => ExitCode::SUCCESS,
        }
    }

    fn print(outcome: &Outcome, json: bool) {
        match json {
            true => println!("{:#}", outcome.data),
            false => println!("{}", outcome.lines.join("\n")),
        }
    }

    fn failure(error: &CliError, json: bool) -> ExitCode {
        match json {
            true => eprintln!(
                "{:#}",
                json!({ "error": error.to_string(), "code": error.code() })
            ),
            false => eprintln!("sluice: {error}"),
        }
        ExitCode::from(error.exit_code())
    }
}
