use serde_json::Value;

use crate::StepKind;

#[derive(Debug, Clone)]
pub struct Step {
    pub kind: StepKind,
    pub path: String,
    pub body: Value,
    pub says: String,
}

impl Step {
    pub fn save(path: String, body: Value, says: String) -> Self {
        Self {
            kind: StepKind::Save,
            path,
            body,
            says,
        }
    }

    pub fn make_key(path: String, body: Value, says: String) -> Self {
        Self {
            kind: StepKind::MakeKey,
            path,
            body,
            says,
        }
    }

    pub fn remove(path: String, says: String) -> Self {
        Self {
            kind: StepKind::Remove,
            path,
            body: Value::Null,
            says,
        }
    }
}
