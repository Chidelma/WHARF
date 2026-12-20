use crate::{AccountError, AppName};

pub struct GroupName;

impl GroupName {
    pub fn check(text: &str) -> Result<String, AccountError> {
        AppName::check(text).map_err(|_| AccountError::BadGroupName)
    }
}
