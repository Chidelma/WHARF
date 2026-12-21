#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visitor {
    Admin { name: Option<String> },
    Machine { name: Option<String> },
    Person { name: String, vault: String },
    Refused { reason: String },
    Nobody,
}

impl Visitor {
    pub fn is_admin(&self) -> bool {
        matches!(self, Self::Admin { .. } | Self::Machine { .. })
    }

    pub fn is_machine(&self) -> bool {
        matches!(self, Self::Machine { .. })
    }

    pub fn vault(&self) -> Option<&str> {
        match self {
            Self::Person { vault, .. } => Some(vault),
            _ => None,
        }
    }

    pub fn owner(&self) -> Option<String> {
        self.vault().map(String::from)
    }

    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Refused { reason } => Some(reason),
            _ => None,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Admin { name } | Self::Machine { name } => name.as_deref(),
            Self::Person { name, .. } => Some(name),
            Self::Refused { .. } | Self::Nobody => None,
        }
    }
}
