use crate::{BrowseError, S3Error, SpaceHold, SpaceLimits, SpaceRule, Spot};

#[derive(Clone)]
pub struct AppRoom {
    rule: SpaceRule,
    spot: Spot,
}

impl AppRoom {
    pub fn new(rule: SpaceRule, spot: Spot) -> Self {
        Self { rule, spot }
    }

    pub fn check_length(&self, length: Option<u64>) -> Result<u64, S3Error> {
        let limited = self.rule.limits() != SpaceLimits::default();
        match (length, limited) {
            (None, true) => Err(S3Error::MissingContentLength),
            _ => Ok(length.unwrap_or_default()),
        }
    }

    pub fn check_file(&self, bytes: u64) -> Result<(), S3Error> {
        Ok(self.rule.check_file(&self.spot, bytes)?)
    }

    pub fn hold(&self, bytes: u64) -> Result<Option<SpaceHold>, S3Error> {
        let held = self.rule.hold(&self.spot, bytes);
        Ok(held.or_else(|error| self.hold_after_count(error, bytes))?)
    }

    fn hold_after_count(
        &self,
        error: BrowseError,
        bytes: u64,
    ) -> Result<Option<SpaceHold>, BrowseError> {
        match error {
            BrowseError::NoRoom { .. } => {
                self.rule.count_again(&self.spot);
                self.rule.hold(&self.spot, bytes)
            }
            other => Err(other),
        }
    }
}
