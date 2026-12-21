use std::path::PathBuf;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

use wharf_s3::{AwsFiles, BucketState, RemoteSettings, RemoteStore};

use crate::{
    AccountBuckets, BrowseError, BucketName, BucketRequest, BucketView, ConfigFile,
    ConnectedBucket, ProfileProblem, RemoteProblem,
};

pub struct BucketBoard {
    config: Option<PathBuf>,
    buckets: RwLock<Vec<ConnectedBucket>>,
    account: AccountBuckets,
    aws: AwsFiles,
}

impl BucketBoard {
    pub const PLACE_PREFIX: &'static str = "bucket-";
    const DEFAULT_REGION: &'static str = "us-east-1";
    const MOST_NAME_CHARACTERS: usize = 64;
    const ID_LENGTH: usize = 12;
    const WEB_SCHEMES: [&'static str; 2] = ["http://", "https://"];

    pub fn new(config: Option<PathBuf>, buckets: Vec<ConnectedBucket>, aws: AwsFiles) -> Self {
        Self {
            config,
            buckets: RwLock::new(buckets),
            account: AccountBuckets::new(aws.clone()),
            aws,
        }
    }

    pub async fn refresh_account(&self) {
        self.account.refresh().await;
    }

    pub fn problems(&self) -> Vec<ProfileProblem> {
        self.account.listing().problems
    }

    pub fn profiles(&self) -> Vec<String> {
        self.aws.profile_names()
    }

    pub fn credentials_file(&self) -> String {
        self.aws.credentials.display().to_string()
    }

    pub fn is_place(id: &str) -> bool {
        id.starts_with(Self::PLACE_PREFIX)
    }

    pub fn views(&self) -> Vec<BucketView> {
        let mut views: Vec<BucketView> = self.read().iter().map(Self::view_of).collect();
        let account = self.account.listing().buckets;
        views.extend(Self::account_views(&views, &account));
        views
    }

    fn account_views(connected: &[BucketView], account: &[ConnectedBucket]) -> Vec<BucketView> {
        account
            .iter()
            .filter(|bucket| !Self::already_connected(connected, bucket))
            .map(Self::account_view_of)
            .collect()
    }

    fn already_connected(connected: &[BucketView], bucket: &ConnectedBucket) -> bool {
        let wanted = (Self::plain(&bucket.endpoint), bucket.bucket.clone());
        connected
            .iter()
            .any(|view| (Self::plain(&view.endpoint), view.bucket.clone()) == wanted)
    }

    fn account_view_of(bucket: &ConnectedBucket) -> BucketView {
        BucketView {
            automatic: true,
            ..Self::view_of(bucket)
        }
    }

    pub fn matching(&self, endpoint: &str, bucket: &str) -> Option<BucketView> {
        let wanted = (Self::plain(endpoint), bucket.to_string());
        self.views()
            .into_iter()
            .find(|view| (Self::plain(&view.endpoint), view.bucket.clone()) == wanted)
    }

    fn plain(endpoint: &str) -> String {
        endpoint.trim().trim_end_matches('/').to_lowercase()
    }

    pub fn store(&self, place: &str) -> Result<RemoteStore, BrowseError> {
        let bucket = self.connected(place)?;
        let settings = Self::settings_of(&bucket)?;
        Ok(RemoteStore::connect_profile(
            &settings,
            &self.aws,
            &bucket.profile,
        ))
    }

    pub fn connected(&self, place: &str) -> Result<ConnectedBucket, BrowseError> {
        self.find(place)
    }

    pub fn name_of(&self, place: &str) -> Result<String, BrowseError> {
        Ok(self.find(place)?.name)
    }

    pub async fn add(&self, request: BucketRequest) -> Result<BucketView, BrowseError> {
        let profile = self.profile_of(&request.profile)?;
        let bucket = Self::bucket_of(&request, profile)?;
        let settings = Self::settings_of(&bucket)?;
        let store = RemoteStore::connect_profile(&settings, &self.aws, &bucket.profile);
        Self::ready(&store).await?;
        let mut buckets = self.write();
        buckets.push(bucket.clone());
        self.save(&buckets)?;
        Ok(Self::view_of(&bucket))
    }

    pub fn remove(&self, place: &str) -> Result<(), BrowseError> {
        let bucket = self
            .find_connected(place)
            .ok_or_else(|| self.not_removable(place))?;
        let mut buckets = self.write();
        buckets.retain(|kept| kept.id != bucket.id);
        self.save(&buckets)
    }

    fn find(&self, place: &str) -> Result<ConnectedBucket, BrowseError> {
        self.find_connected(place)
            .or_else(|| self.find_account(place))
            .ok_or(BrowseError::NotShared)
    }

    fn find_connected(&self, place: &str) -> Option<ConnectedBucket> {
        Self::with_place(&self.read(), place)
    }

    fn find_account(&self, place: &str) -> Option<ConnectedBucket> {
        Self::with_place(&self.account.listing().buckets, place)
    }

    fn with_place(buckets: &[ConnectedBucket], place: &str) -> Option<ConnectedBucket> {
        let id = place.strip_prefix(Self::PLACE_PREFIX).unwrap_or_default();
        buckets.iter().find(|bucket| bucket.id == id).cloned()
    }

    fn not_removable(&self, place: &str) -> BrowseError {
        self.find_account(place)
            .map_or(BrowseError::NotShared, Self::from_profile)
    }

    fn from_profile(bucket: ConnectedBucket) -> BrowseError {
        BrowseError::BadSetting(format!(
            "\"{}\" comes from the AWS profile \"{}\". It shows while that account has it, so it cannot be disconnected.",
            bucket.name, bucket.profile
        ))
    }

    fn save(&self, buckets: &[ConnectedBucket]) -> Result<(), BrowseError> {
        let path = self.config.as_ref().ok_or_else(|| {
            BrowseError::BadSetting(String::from(
                "This server has no settings file to save buckets in.",
            ))
        })?;
        ConfigFile::save_buckets(path, buckets)
    }

    async fn ready(store: &RemoteStore) -> Result<(), BrowseError> {
        let state = store.bucket_state().await.map_err(Self::remote)?;
        match state {
            BucketState::Ready => Ok(()),
            BucketState::Missing => store.create_bucket().await.map_err(Self::remote),
        }
    }

    fn profile_of(&self, profile: &str) -> Result<String, BrowseError> {
        let name = Self::profile_name(profile);
        match self.aws.has_profile(&name) {
            true => Ok(name),
            false => Err(BrowseError::BadSetting(self.no_profile(&name))),
        }
    }

    fn profile_name(profile: &str) -> String {
        match profile.trim().is_empty() {
            true => ConnectedBucket::DEFAULT_PROFILE.to_string(),
            false => profile.trim().to_string(),
        }
    }

    fn no_profile(&self, name: &str) -> String {
        format!(
            "The server has no AWS profile \"{name}\". Add it to {} on the server, then try again:\n\n[{name}]\naws_access_key_id = YOUR_ACCESS_KEY_ID\naws_secret_access_key = YOUR_SECRET_ACCESS_KEY",
            self.credentials_file()
        )
    }

    fn bucket_of(request: &BucketRequest, profile: String) -> Result<ConnectedBucket, BrowseError> {
        Self::check_name(&request.name)?;
        Self::check_endpoint(&request.endpoint)?;
        BucketName::check(&request.bucket)
            .map_err(|error| BrowseError::BadSetting(error.to_string()))?;
        Ok(ConnectedBucket {
            id: uuid::Uuid::new_v4().simple().to_string()[..Self::ID_LENGTH].to_string(),
            name: request.name.trim().to_string(),
            endpoint: request.endpoint.trim().trim_end_matches('/').to_string(),
            region: Self::region_of(&request.region),
            bucket: request.bucket.clone(),
            profile,
            path_style: true,
        })
    }

    fn check_name(name: &str) -> Result<(), BrowseError> {
        let length = name.trim().chars().count();
        match (1..=Self::MOST_NAME_CHARACTERS).contains(&length) {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(String::from(
                "Enter a name of 1 to 64 characters.",
            ))),
        }
    }

    fn check_endpoint(endpoint: &str) -> Result<(), BrowseError> {
        let web = Self::WEB_SCHEMES
            .iter()
            .any(|scheme| endpoint.trim().starts_with(scheme));
        match web {
            true => Ok(()),
            false => Err(BrowseError::BadSetting(String::from(
                "The endpoint must start with https:// or http://.",
            ))),
        }
    }

    fn region_of(region: &str) -> String {
        match region.trim().is_empty() {
            true => Self::DEFAULT_REGION.to_string(),
            false => region.trim().to_string(),
        }
    }

    fn settings_of(bucket: &ConnectedBucket) -> Result<RemoteSettings, BrowseError> {
        let mut settings =
            RemoteSettings::new(&bucket.endpoint, &bucket.region, &bucket.bucket, "")
                .map_err(|error| BrowseError::BadSetting(error.to_string()))?;
        settings.path_style = bucket.path_style;
        Ok(settings)
    }

    fn view_of(bucket: &ConnectedBucket) -> BucketView {
        BucketView {
            id: format!("{}{}", Self::PLACE_PREFIX, bucket.id),
            name: bucket.name.clone(),
            bucket: bucket.bucket.clone(),
            endpoint: bucket.endpoint.clone(),
            profile: bucket.profile.clone(),
            automatic: false,
        }
    }

    fn remote(error: wharf_s3::RemoteError) -> BrowseError {
        BrowseError::Remote(RemoteProblem::sentence(&error))
    }

    fn read(&self) -> RwLockReadGuard<'_, Vec<ConnectedBucket>> {
        self.buckets
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn write(&self) -> RwLockWriteGuard<'_, Vec<ConnectedBucket>> {
        self.buckets
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
