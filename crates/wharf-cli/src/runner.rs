use serde_json::{Value, json};

use crate::{
    AppKey, AppReport, CliError, GroupPlanner, KeyFile, KeyPlace, Outcome, Plan, ServerLink, Step,
    StepKind,
};

pub struct Runner<'a> {
    link: &'a ServerLink,
    dry_run: bool,
    place: KeyPlace,
}

impl<'a> Runner<'a> {
    const NOTHING: &'static str = "Nothing to change.";
    const ONCE: &'static str = "Save the secret key now. Wharf never shows it again.";

    pub fn new(link: &'a ServerLink, dry_run: bool, place: KeyPlace) -> Self {
        Self {
            link,
            dry_run,
            place,
        }
    }

    pub fn run(&self, plan: &Plan) -> Result<Outcome, CliError> {
        let mut lines = Vec::new();
        let mut keys = Vec::new();
        let mut done = Vec::new();
        let mut failure = None;
        for step in &plan.steps {
            match self.act(step) {
                Ok(key) => {
                    done.push(&step.says);
                    lines.push(self.line(step));
                    lines.extend(key.iter().flat_map(Self::key_lines));
                    keys.extend(key);
                }
                Err(error) => {
                    failure = Some(error);
                    break;
                }
            }
        }
        lines.extend(Self::nothing(plan));
        lines.extend(plan.notes.iter().cloned());
        let data = json!({
            "dry_run": self.dry_run, "changes": done, "notes": plan.notes, "keys": keys
        });
        match (done.is_empty(), failure) {
            (true, Some(error)) => Err(error),
            (_, failure) => Ok(Outcome::new(lines, data).stopped_by(failure)),
        }
    }

    fn nothing(plan: &Plan) -> Option<String> {
        (plan.steps.is_empty() && plan.notes.is_empty()).then(|| String::from(Self::NOTHING))
    }

    fn line(&self, step: &Step) -> String {
        match self.dry_run {
            true => format!("Would do: {}.", step.says),
            false => format!("Done: {}.", step.says),
        }
    }

    fn act(&self, step: &Step) -> Result<Option<Value>, CliError> {
        match (self.dry_run, step.kind) {
            (true, _) => Ok(None),
            (false, StepKind::MakeKey) => self.make_key(step).map(Some),
            (false, _) => self.link.send(step).map(|_| None),
        }
    }

    fn make_key(&self, step: &Step) -> Result<Value, CliError> {
        let report: AppReport = self.link.get(GroupPlanner::PATH)?;
        let file = self
            .place
            .path_for(&Self::app_of(step))
            .map(|path| KeyFile::prepare(path, self.place.may_replace()))
            .transpose()?;
        let answer = self.link.send(step)?;
        let key: AppKey =
            serde_json::from_value(answer).map_err(|error| CliError::Refused(error.to_string()))?;
        match file {
            Some(file) => Self::kept(&key, file, &report.address),
            None => Ok(json!({
                "app": key.name, "access_key": key.access_key, "secret_key": key.secret_key,
                "endpoint": report.address, "folder": key.folder_text(), "access": key.access_text()
            })),
        }
    }

    fn kept(key: &AppKey, file: KeyFile, address: &str) -> Result<Value, CliError> {
        let path = file.save(&key.lines(address))?;
        Ok(json!({ "app": key.name, "file": path.display().to_string() }))
    }

    fn app_of(step: &Step) -> String {
        step.body["name"].as_str().unwrap_or_default().to_string()
    }

    fn key_lines(key: &Value) -> Vec<String> {
        let text = |name: &str| key[name].as_str().unwrap_or_default().to_string();
        match key["file"].as_str() {
            Some(file) => vec![format!(
                "The key is in {file}. Only you can read that file."
            )],
            None => vec![
                format!("Endpoint:   {}", text("endpoint")),
                format!("Bucket:     {}", text("app")),
                format!("Folder:     {}", text("folder")),
                format!("Access:     {}", text("access")),
                format!("Access key: {}", text("access_key")),
                format!("Secret key: {}", text("secret_key")),
                String::from(Self::ONCE),
            ],
        }
    }
}
