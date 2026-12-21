use std::fmt::{Display, Formatter, Result as Shown};
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::CliError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Size(pub Option<u64>);

impl Size {
    const NONE: &'static str = "none";
    const UNITS: [(&'static str, u64); 5] = [
        ("TB", 1_000_000_000_000),
        ("GB", 1_000_000_000),
        ("MB", 1_000_000),
        ("KB", 1_000),
        ("B", 1),
    ];

    fn read(text: &str) -> Option<Self> {
        let plain = text.trim().to_ascii_uppercase();
        Self::UNITS
            .iter()
            .find_map(|(unit, bytes)| plain.strip_suffix(unit).map(|amount| (amount, *bytes)))
            .and_then(|(amount, unit)| Self::bytes(amount.trim(), unit))
            .map(|bytes| Self(Some(bytes)))
    }

    fn bytes(amount: &str, unit: u64) -> Option<u64> {
        let amount: u64 = amount.parse().ok()?;
        amount.checked_mul(unit).filter(|bytes| *bytes > 0)
    }
}

impl FromStr for Size {
    type Err = CliError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let none = text.trim().eq_ignore_ascii_case(Self::NONE);
        none.then_some(Self(None))
            .or_else(|| Self::read(text))
            .ok_or_else(|| {
                CliError::BadInput(format!(
                    "\"{text}\" is not a size. Write a whole number and a unit, such as 5GB or 500MB, or none"
                ))
            })
    }
}

impl TryFrom<String> for Size {
    type Error = CliError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Size> for String {
    fn from(size: Size) -> Self {
        size.to_string()
    }
}

impl Display for Size {
    fn fmt(&self, page: &mut Formatter<'_>) -> Shown {
        let bytes = self.0.unwrap_or_default();
        let unit = Self::UNITS
            .iter()
            .find(|(_, unit)| bytes > 0 && bytes.is_multiple_of(*unit));
        match unit {
            Some((name, unit)) => write!(page, "{}{name}", bytes / unit),
            None => page.write_str(Self::NONE),
        }
    }
}
