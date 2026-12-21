use std::sync::RwLock;

use wharf_s3::{AccountBucket, AwsFiles, RemoteError, RemoteSettings, RemoteStore};

use crate::{AccountListing, ConnectedBucket};

pub struct AccountBuckets {
    aws: AwsFiles,
    listing: RwLock<AccountListing>,
}

impl AccountBuckets {
    const REGION_KEY: &'static str = "region";
    const ENDPOINT_KEY: &'static str = "endpoint_url";
    const DEFAULT_REGION: &'static str = "us-east-1";
    const NO_BUCKET: &'static str = "";
    const ID_START: &'static str = "aws-";

    pub fn new(aws: AwsFiles) -> Self {
        Self {
            aws,
            listing: RwLock::new(AccountListing::default()),
        }
    }

    pub async fn refresh(&self) {
        let listing = self.listing_of_every_profile().await;
        *self
            .listing
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = listing;
    }

    async fn listing_of_every_profile(&self) -> AccountListing {
        let mut listing = AccountListing::default();
        for profile in self.aws.profile_names() {
            listing.add(&profile, self.buckets_of(&profile).await);
        }
        listing
    }

    pub fn listing(&self) -> AccountListing {
        self.listing
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    async fn buckets_of(&self, profile: &str) -> Result<Vec<ConnectedBucket>, RemoteError> {
        let region = self.region_of(profile);
        let settings = self.settings_of(profile, &region)?;
        let store = RemoteStore::connect_profile(&settings, &self.aws, profile);
        let found = store.account_buckets().await?;
        Ok(found
            .iter()
            .map(|bucket| self.connected_of(profile, &region, bucket))
            .collect())
    }

    fn settings_of(&self, profile: &str, region: &str) -> Result<RemoteSettings, RemoteError> {
        RemoteSettings::new(
            &self.endpoint_of(profile, region),
            region,
            Self::NO_BUCKET,
            Self::NO_BUCKET,
        )
        .map_err(|error| RemoteError::request(Self::ENDPOINT_KEY, error))
    }

    fn connected_of(&self, profile: &str, region: &str, bucket: &AccountBucket) -> ConnectedBucket {
        let region = bucket.region.clone().unwrap_or_else(|| region.to_string());
        ConnectedBucket {
            id: format!(
                "{}{}-{}",
                Self::ID_START,
                Self::hex_of(profile),
                bucket.name
            ),
            name: bucket.name.clone(),
            endpoint: self.endpoint_of(profile, &region),
            region,
            bucket: bucket.name.clone(),
            profile: profile.to_string(),
            path_style: true,
        }
    }

    fn region_of(&self, profile: &str) -> String {
        self.aws
            .setting(profile, Self::REGION_KEY)
            .unwrap_or_else(|| Self::DEFAULT_REGION.to_string())
    }

    fn endpoint_of(&self, profile: &str, region: &str) -> String {
        self.aws
            .setting(profile, Self::ENDPOINT_KEY)
            .map(|endpoint| endpoint.trim_end_matches('/').to_string())
            .unwrap_or_else(|| format!("https://s3.{region}.amazonaws.com"))
    }

    fn hex_of(profile: &str) -> String {
        profile.bytes().map(|byte| format!("{byte:02x}")).collect()
    }
}
