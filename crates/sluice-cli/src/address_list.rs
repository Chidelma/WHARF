use sluice_accounts::AddressRange;

use crate::CliError;

pub struct AddressList;

impl AddressList {
    pub fn checked(addresses: &[String]) -> Result<Vec<String>, CliError> {
        addresses
            .iter()
            .map(|address| AddressRange::parse(address).map(String::from))
            .collect::<Result<_, _>>()
            .map_err(CliError::BadInput)
    }
}
