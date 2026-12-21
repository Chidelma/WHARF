use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::ServerError;

pub struct AddressRule;

impl AddressRule {
    const VPN_NETWORK: u32 = 0x6440_0000;
    const VPN_MASK: u32 = 0xFFC0_0000;
    const UNIQUE_LOCAL_NETWORK: u16 = 0xFC00;
    const UNIQUE_LOCAL_MASK: u16 = 0xFE00;

    pub fn check(address: IpAddr) -> Result<(), ServerError> {
        Self::is_allowed(address)
            .then_some(())
            .ok_or(ServerError::PublicAddress(address))
    }

    pub fn check_in_container(address: IpAddr) -> Result<(), ServerError> {
        [Self::is_allowed(address), address.is_unspecified()]
            .contains(&true)
            .then_some(())
            .ok_or(ServerError::PublicAddress(address))
    }

    fn is_allowed(address: IpAddr) -> bool {
        match address {
            IpAddr::V4(version_four) => Self::allows_version_four(version_four),
            IpAddr::V6(version_six) => Self::allows_version_six(version_six),
        }
    }

    fn allows_version_four(address: Ipv4Addr) -> bool {
        let vpn = u32::from(address) & Self::VPN_MASK == Self::VPN_NETWORK;
        [address.is_loopback(), address.is_private(), vpn].contains(&true)
    }

    fn allows_version_six(address: Ipv6Addr) -> bool {
        let unique_local =
            address.segments()[0] & Self::UNIQUE_LOCAL_MASK == Self::UNIQUE_LOCAL_NETWORK;
        [address.is_loopback(), unique_local].contains(&true)
    }
}
