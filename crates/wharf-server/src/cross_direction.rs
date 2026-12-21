use crate::{BrowseError, BucketBoard, CrossRequest};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossDirection {
    Upload,
    Download,
}

impl CrossDirection {
    pub fn of(request: &CrossRequest) -> Result<Self, BrowseError> {
        let from = BucketBoard::is_place(&request.from);
        let to = BucketBoard::is_place(&request.to);
        match (from, to) {
            (false, true) => Ok(Self::Upload),
            (true, false) => Ok(Self::Download),
            _ => Err(BrowseError::BadSetting(String::from(
                "Copy goes from a drive to a bucket or from a bucket to a drive.",
            ))),
        }
    }
}
