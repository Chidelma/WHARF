#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceId {
    Drive(String),
    Mine(String),
    Shared(String),
}

impl PlaceId {
    const MINE: &'static str = "mine-";
    const SHARED: &'static str = "shared-";

    pub fn parse(id: &str) -> Self {
        let mine = id.strip_prefix(Self::MINE).map(String::from);
        let shared = id.strip_prefix(Self::SHARED).map(String::from);
        mine.map(Self::Mine)
            .or_else(|| shared.map(Self::Shared))
            .unwrap_or_else(|| Self::Drive(id.to_string()))
    }

    pub fn mine(drive: &str) -> String {
        format!("{}{drive}", Self::MINE)
    }

    pub fn shared(drive: &str) -> String {
        format!("{}{drive}", Self::SHARED)
    }

    pub fn is_for_people(id: &str) -> bool {
        !matches!(Self::parse(id), Self::Drive(_))
    }
}
