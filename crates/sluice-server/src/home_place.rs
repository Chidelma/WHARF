use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HomePlace {
    Mine,
    Shared,
}

impl HomePlace {
    pub fn title(self) -> &'static str {
        match self {
            Self::Mine => "My files",
            Self::Shared => "Shared",
        }
    }
}
