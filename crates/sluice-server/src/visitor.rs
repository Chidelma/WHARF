#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visitor {
    Admin { name: Option<String> },
    Person { name: String, vault: String },
    Nobody,
}

impl Visitor {
    pub fn is_admin(&self) -> bool {
        matches!(self, Self::Admin { .. })
    }

    pub fn vault(&self) -> Option<&str> {
        match self {
            Self::Person { vault, .. } => Some(vault),
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Admin { name } => name.as_deref(),
            Self::Person { name, .. } => Some(name),
            Self::Nobody => None,
        }
    }
}
