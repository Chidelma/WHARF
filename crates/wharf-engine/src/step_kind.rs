#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepKind {
    Uploaded,
    Restored,
    Trashed,
    Forgot,
    Matched,
    Nothing,
    Skipped(String),
    Failed(String),
}
