use crate::{Step, StepKind};

#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub steps: Vec<Step>,
    pub notes: Vec<String>,
}

impl Plan {
    pub fn of(step: Step) -> Self {
        Self {
            steps: vec![step],
            notes: Vec::new(),
        }
    }

    pub fn note(text: String) -> Self {
        Self {
            steps: Vec::new(),
            notes: vec![text],
        }
    }

    pub fn when(needed: bool, step: impl FnOnce() -> Step) -> Self {
        Self {
            steps: needed.then(step).into_iter().collect(),
            notes: Vec::new(),
        }
    }

    pub fn and(mut self, other: Self) -> Self {
        self.steps.extend(other.steps);
        self.notes.extend(other.notes);
        self
    }

    pub fn makes_keys(&self) -> bool {
        self.steps.iter().any(|step| step.kind == StepKind::MakeKey)
    }
}
