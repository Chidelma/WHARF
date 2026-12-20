#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Save,
    MakeKey,
    Remove,
}
