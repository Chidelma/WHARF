#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Missing,
    New,
    Unchanged,
    Edited,
    Removed,
}

impl Change {
    pub fn between<T: PartialEq>(before: Option<&T>, now: Option<&T>) -> Self {
        Self::compare(before, now)
    }

    fn compare<T: PartialEq>(before: Option<&T>, now: Option<&T>) -> Self {
        match (before, now) {
            (None, None) => Self::Missing,
            (None, Some(_)) => Self::New,
            (Some(_), None) => Self::Removed,
            (Some(old), Some(current)) if old == current => Self::Unchanged,
            (Some(_), Some(_)) => Self::Edited,
        }
    }
}
