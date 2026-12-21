use wharf_core::RelativePath;
use wharf_s3::{RemoteListing, RemoteStore};

use crate::{DriveMarker, ServiceError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BucketClaim {
    drive_id: String,
    bucket: String,
}

impl BucketClaim {
    pub fn new(drive_id: &str, bucket: &str) -> Self {
        Self {
            drive_id: drive_id.to_string(),
            bucket: bucket.to_string(),
        }
    }

    pub async fn take(&self, store: &RemoteStore) -> Result<(), ServiceError> {
        let owner = store.read_text(&Self::path()?).await?;
        let listing = store.list().await?;
        self.check_free(owner, &listing)?;
        self.write(store).await
    }

    pub async fn write(&self, store: &RemoteStore) -> Result<(), ServiceError> {
        Ok(store
            .put_text(&Self::path()?, &format!("{}\n", self.drive_id))
            .await?)
    }

    pub fn for_drive(&self, drive_id: &str) -> Self {
        Self::new(drive_id, &self.bucket)
    }

    pub async fn check(&self, store: &RemoteStore) -> Result<(), ServiceError> {
        let owner = store.read_text(&Self::path()?).await?;
        self.check_owner(owner.as_deref())
    }

    fn check_free(
        &self,
        owner: Option<String>,
        listing: &RemoteListing,
    ) -> Result<(), ServiceError> {
        match owner {
            Some(owner) => self.check_owner(Some(&owner)),
            None => self.check_empty(listing),
        }
    }

    fn check_owner(&self, owner: Option<&str>) -> Result<(), ServiceError> {
        match owner.map(str::trim) == Some(self.drive_id.as_str()) {
            true => Ok(()),
            false => Err(ServiceError::BucketClaimed(self.bucket.clone())),
        }
    }

    fn check_empty(&self, listing: &RemoteListing) -> Result<(), ServiceError> {
        match listing.objects.is_empty() && listing.skipped.is_empty() {
            true => Ok(()),
            false => Err(ServiceError::BucketNotEmpty(self.bucket.clone())),
        }
    }

    fn path() -> Result<RelativePath, ServiceError> {
        Ok(RelativePath::parse(DriveMarker::FILE_NAME)?)
    }
}
