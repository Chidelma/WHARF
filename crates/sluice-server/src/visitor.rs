#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visitor {
    Admin { name: Option<String> },
    Person { name: String, vault: String },
    AppKeeper,
    Refused { reason: String },
    Nobody,
}

impl Visitor {
    pub fn is_admin(&self) -> bool {
        matches!(self, Self::Admin { .. })
    }

    pub fn keeps_apps(&self) -> bool {
        matches!(self, Self::Admin { .. } | Self::AppKeeper)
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
            Self::Admin { name } => name.as_deref(),
            Self::Person { name, .. } => Some(name),
            Self::AppKeeper | Self::Refused { .. } | Self::Nobody => None,
        }
    }
}
