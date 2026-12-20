use serde_json::Value;

use crate::CliError;

#[derive(Debug, Default)]
pub struct Outcome {
    pub lines: Vec<String>,
    pub data: Value,
    pub failure: Option<CliError>,
}

impl Outcome {
    pub fn new(lines: Vec<String>, data: Value) -> Self {
        Self {
            lines,
            data,
            failure: None,
        }
    }

    pub fn stopped_by(self, failure: Option<CliError>) -> Self {
        Self { failure, ..self }
    }
}
