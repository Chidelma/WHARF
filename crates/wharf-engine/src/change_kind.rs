use crate::StepKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeKind {
    Uploaded,
    Restored,
    Trashed,
    Failed(String),
}

impl ChangeKind {
    pub fn of(step: &StepKind) -> Option<Self> {
        match step {
            StepKind::Uploaded => Some(Self::Uploaded),
            StepKind::Restored => Some(Self::Restored),
            StepKind::Trashed => Some(Self::Trashed),
            StepKind::Failed(message) => Some(Self::Failed(message.clone())),
            StepKind::Forgot | StepKind::Matched | StepKind::Nothing | StepKind::Skipped(_) => None,
        }
    }
}
