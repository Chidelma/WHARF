use std::net::IpAddr;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AdminNetwork {
    base: IpAddr,
    prefix: u32,
}

impl AdminNetwork {
    const FOUR_BITS: u32 = 32;
    const SIX_BITS: u32 = 128;
    const SLASH: char = '/';

    pub fn parse(text: &str) -> Result<Self, String> {
        let (address, prefix) = Self::split(text.trim());
        let base = IpAddr::from_str(address).map_err(|_| Self::problem(text))?;
        let width = Self::width_of(base);
        let prefix = Self::prefix_of(prefix, width).ok_or_else(|| Self::problem(text))?;
        Ok(Self { base, prefix })
    }

    pub fn contains(&self, address: IpAddr) -> bool {
        Self::compare(self.base, address.to_canonical(), self.prefix)
    }

    fn compare(base: IpAddr, address: IpAddr, prefix: u32) -> bool {
        match (base, address) {
            (IpAddr::V4(base), IpAddr::V4(other)) => Self::same_bits(
                u32::from(base).into(),
                u32::from(other).into(),
                Self::FOUR_BITS - prefix,
            ),
            (IpAddr::V6(base), IpAddr::V6(other)) => {
                Self::same_bits(u128::from(base), u128::from(other), Self::SIX_BITS - prefix)
            }
            _ => false,
        }
    }

    fn same_bits(first: u128, second: u128, ignored: u32) -> bool {
        first.checked_shr(ignored).unwrap_or(0) == second.checked_shr(ignored).unwrap_or(0)
    }

    fn split(text: &str) -> (&str, Option<&str>) {
        text.split_once(Self::SLASH)
            .map_or((text, None), |(address, prefix)| (address, Some(prefix)))
    }

    fn width_of(address: IpAddr) -> u32 {
        match address {
            IpAddr::V4(_) => Self::FOUR_BITS,
            IpAddr::V6(_) => Self::SIX_BITS,
        }
    }

    fn prefix_of(text: Option<&str>, width: u32) -> Option<u32> {
        Self::within(Self::digits(text, width)?, width)
    }

    fn digits(text: Option<&str>, width: u32) -> Option<u32> {
        text.map_or(Some(width), |digits| digits.trim().parse().ok())
    }

    fn within(prefix: u32, width: u32) -> Option<u32> {
        (prefix <= width).then_some(prefix)
    }

    fn problem(text: &str) -> String {
        format!("\"{text}\" is not an address or a network, such as 192.168.1.20 or 192.168.1.0/24")
    }
}

impl TryFrom<String> for AdminNetwork {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text)
    }
}

impl From<AdminNetwork> for String {
    fn from(network: AdminNetwork) -> Self {
        format!("{}/{}", network.base, network.prefix)
    }
}
