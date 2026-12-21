use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GroupKey {
    pub name: String,
    pub access_key: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub read_only: bool,
}

impl GroupKey {
    pub fn shown(&self) -> String {
        format!("{} ({}, {})", self.name, self.folder(), self.access())
    }

    fn folder(&self) -> String {
        match self.prefix.is_empty() {
            true => String::from("whole bucket"),
            false => format!("folder {}", self.prefix),
        }
    }

    fn access(&self) -> &'static str {
        match self.read_only {
            true => "read only",
            false => "read and write",
        }
    }
}
