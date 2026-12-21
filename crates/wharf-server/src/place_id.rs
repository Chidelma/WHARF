#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceId {
    Drive(String),
    Mine(String),
    Shared(String),
    Machine(String),
}

impl PlaceId {
    const MINE: &'static str = "mine-";
    const SHARED: &'static str = "shared-";
    const MACHINE: &'static str = "computer-";

    pub fn parse(id: &str) -> Self {
        let mine = id.strip_prefix(Self::MINE).map(String::from);
        let shared = id.strip_prefix(Self::SHARED).map(String::from);
        let machine = id.strip_prefix(Self::MACHINE).map(String::from);
        mine.map(Self::Mine)
            .or_else(|| shared.map(Self::Shared))
            .or_else(|| machine.map(Self::Machine))
            .unwrap_or_else(|| Self::Drive(id.to_string()))
    }

    pub fn mine(drive: &str) -> String {
        format!("{}{drive}", Self::MINE)
    }

    pub fn shared(drive: &str) -> String {
        format!("{}{drive}", Self::SHARED)
    }

    pub fn machine(drive: &str) -> String {
        format!("{}{drive}", Self::MACHINE)
    }

    pub fn is_for_people(id: &str) -> bool {
        matches!(Self::parse(id), Self::Mine(_) | Self::Shared(_))
    }
}
