use std::time::Duration;

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::http::{Response, StatusCode};
use ureq::tls::{RootCerts, TlsConfig};
use ureq::{Agent, Body, Error};

use crate::{CliError, Step, StepKind};

pub struct ServerLink {
    agent: Agent,
    address: String,
    key: Option<String>,
}

impl ServerLink {
    const PATIENCE: Duration = Duration::from_secs(60);
    const AUTHORIZATION: &'static str = "Authorization";
    const CONTENT_TYPE: &'static str = "Content-Type";
    const JSON: &'static str = "application/json";
    const STRANGE: &'static str = "the answer is not from Sluice. Check the address";

    pub fn new(address: &str, key: Option<String>) -> Self {
        let tls = TlsConfig::builder()
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent = Agent::config_builder()
            .tls_config(tls)
            .proxy(None)
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Self::PATIENCE))
            .build()
            .new_agent();
        Self {
            agent,
            address: address.trim_end_matches('/').to_string(),
            key,
        }
    }

    pub fn part(text: &str) -> String {
        utf8_percent_encode(text, NON_ALPHANUMERIC).to_string()
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, CliError> {
        let request = self.agent.get(self.url(path));
        let request = self.signature().iter().fold(request, |request, key| {
            request.header(Self::AUTHORIZATION, key)
        });
        let answer = self.read(request.call())?;
        serde_json::from_value(answer).map_err(|_| self.strange())
    }

    pub fn send(&self, step: &Step) -> Result<Value, CliError> {
        match step.kind {
            StepKind::Remove => self.remove(step),
            StepKind::Save | StepKind::MakeKey => self.post(step),
        }
    }

    fn remove(&self, step: &Step) -> Result<Value, CliError> {
        let request = self.agent.delete(self.url(&step.path));
        let request = self.signature().iter().fold(request, |request, key| {
            request.header(Self::AUTHORIZATION, key)
        });
        self.read(request.call())
    }

    fn post(&self, step: &Step) -> Result<Value, CliError> {
        let request = self.agent.post(self.url(&step.path));
        let request = self.signature().iter().fold(request, |request, key| {
            request.header(Self::AUTHORIZATION, key)
        });
        let request = request.header(Self::CONTENT_TYPE, Self::JSON);
        self.read(request.send(step.body.to_string()))
    }

    fn signature(&self) -> Option<String> {
        self.key.as_ref().map(|key| format!("Bearer {key}"))
    }

    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.address)
    }

    fn read(&self, answer: Result<Response<Body>, Error>) -> Result<Value, CliError> {
        let mut answer = answer.map_err(|error| self.not_reached(&error.to_string()))?;
        let text = answer.body_mut().read_to_string();
        let text = text.map_err(|error| self.not_reached(&error.to_string()))?;
        let body = Self::value_of(&text);
        match answer.status().is_success() {
            true => body.ok_or_else(|| self.strange()),
            false => Err(self.refusal(answer.status(), body)),
        }
    }

    fn value_of(text: &str) -> Option<Value> {
        match text.is_empty() {
            true => Some(Value::Null),
            false => serde_json::from_str(text).ok(),
        }
    }

    fn refusal(&self, status: StatusCode, body: Option<Value>) -> CliError {
        let message = body.as_ref().and_then(|body| body["message"].as_str());
        let text = message.map_or_else(|| format!("the server answered {status}"), String::from);
        match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => CliError::NoAccess(text),
            StatusCode::NOT_FOUND => CliError::NotFound(text),
            StatusCode::BAD_REQUEST => CliError::BadInput(text),
            _ => CliError::Refused(text),
        }
    }

    fn strange(&self) -> CliError {
        self.not_reached(Self::STRANGE)
    }

    fn not_reached(&self, reason: &str) -> CliError {
        CliError::NotReached {
            address: self.address.clone(),
            reason: reason.to_string(),
        }
    }
}
