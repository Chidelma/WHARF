use wharf_engine::{ChangeKind, FileChange};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Activity {
    pub path: String,
    pub kind: ChangeKind,
    pub at_millis: i64,
}

impl Activity {
    pub fn of(change: &FileChange, at_millis: i64) -> Self {
        Self {
            path: change.path.clone(),
            kind: change.kind.clone(),
            at_millis,
        }
    }
}
