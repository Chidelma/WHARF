use std::path::Path;

use aws_config::profile::ProfileFileCredentialsProvider;
use aws_sdk_s3::Client;
use aws_sdk_s3::config::ProvideCredentials;
use aws_sdk_s3::config::{
    BehaviorVersion, Config, Credentials, Region, RequestChecksumCalculation,
    ResponseChecksumValidation,
};
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::operation::create_bucket::{CreateBucketError, CreateBucketOutput};
use aws_sdk_s3::operation::get_object::{GetObjectError, GetObjectOutput};
use aws_sdk_s3::operation::head_bucket::{HeadBucketError, HeadBucketOutput};
use aws_sdk_s3::operation::head_object::{HeadObjectError, HeadObjectOutput};
use aws_sdk_s3::primitives::ByteStream;
use aws_sdk_s3::types::{Bucket, BucketLocationConstraint, CreateBucketConfiguration, Object};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use wharf_core::{RelativePath, RemoteObject};

use crate::multipart_upload::MultipartUpload;
use crate::{
    AccessKey, AccountBucket, AwsFiles, BucketBrowser, BucketState, CopySource, EtagText,
    ObjectPrefix, RemoteError, RemoteListing, RemoteSettings, TransferSizes,
};

#[derive(Debug, Clone)]
pub struct RemoteStore {
    client: Client,
    bucket: String,
    region: String,
    prefix: ObjectPrefix,
    sizes: TransferSizes,
}

impl RemoteStore {
    const CREDENTIAL_SOURCE: &'static str = "wharf";
    const CHECK: &'static str = "open the bucket";
    const CREATE: &'static str = "create the bucket";
    const REGIONS_WITHOUT_LOCATION: [&'static str; 2] = ["us-east-1", "auto"];
    const LIST: &'static str = "list the bucket";
    const LIST_BUCKETS: &'static str = "list the account's buckets";
    const HEAD: &'static str = "describe an object";
    const UPLOAD: &'static str = "store an object";
    const DELETE: &'static str = "delete an object";
    const COPY: &'static str = "copy an object";
    const READ: &'static str = "read an object";
    const DOWNLOAD: &'static str = "send an object";

    pub fn connect(settings: &RemoteSettings, key: &AccessKey) -> Self {
        let credentials =
            Credentials::new(&key.id, &key.secret, None, None, Self::CREDENTIAL_SOURCE);
        Self::built(settings, credentials)
    }

    pub fn connect_profile(settings: &RemoteSettings, files: &AwsFiles, profile: &str) -> Self {
        let provider = ProfileFileCredentialsProvider::builder()
            .profile_files(files.profile_files())
            .profile_name(profile)
            .build();
        Self::built(settings, provider)
    }

    fn built(settings: &RemoteSettings, credentials: impl ProvideCredentials + 'static) -> Self {
        let config = Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(settings.region.clone()))
            .endpoint_url(&settings.endpoint)
            .credentials_provider(credentials)
            .force_path_style(settings.path_style)
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
            .response_checksum_validation(ResponseChecksumValidation::WhenRequired)
            .build();
        Self {
            client: Client::from_conf(config),
            bucket: settings.bucket.clone(),
            region: settings.region.clone(),
            prefix: settings.prefix.clone(),
            sizes: TransferSizes::default(),
        }
    }

    pub fn with_sizes(self, sizes: TransferSizes) -> Self {
        Self { sizes, ..self }
    }

    pub async fn bucket_state(&self) -> Result<BucketState, RemoteError> {
        let result = self.client.head_bucket().bucket(&self.bucket).send().await;
        Self::ready_or_missing(result)
    }

    pub async fn create_bucket(&self) -> Result<(), RemoteError> {
        let result = self
            .client
            .create_bucket()
            .bucket(&self.bucket)
            .set_create_bucket_configuration(self.bucket_configuration())
            .send()
            .await;
        Self::created_or_ours(result)
    }

    pub async fn account_buckets(&self) -> Result<Vec<AccountBucket>, RemoteError> {
        let mut buckets = Vec::new();
        self.read_bucket_pages(&mut buckets).await?;
        Ok(buckets)
    }

    async fn read_bucket_pages(&self, buckets: &mut Vec<AccountBucket>) -> Result<(), RemoteError> {
        let mut pages = self.client.list_buckets().into_paginator().send();
        while let Some(page) = pages.next().await {
            let page = page.map_err(|error| RemoteError::request(Self::LIST_BUCKETS, error))?;
            buckets.extend(page.buckets().iter().filter_map(Self::account_bucket_of));
        }
        Ok(())
    }

    fn account_bucket_of(bucket: &Bucket) -> Option<AccountBucket> {
        Some(AccountBucket {
            name: bucket.name()?.to_string(),
            region: bucket.bucket_region().map(String::from),
        })
    }

    pub async fn list(&self) -> Result<RemoteListing, RemoteError> {
        let mut listing = RemoteListing::default();
        self.read_all_pages(&mut listing).await?;
        self.fill_missing_tags(&mut listing).await?;
        Ok(listing)
    }

    pub async fn head(&self, path: &RelativePath) -> Result<Option<RemoteObject>, RemoteError> {
        let result = self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await;
        Self::found_or_missing(result)
    }

    pub async fn upload(
        &self,
        path: &RelativePath,
        file: &Path,
    ) -> Result<RemoteObject, RemoteError> {
        let size = Self::file_size(file).await?;
        let key = self.prefix.key_for(path);
        let etag = self.send_file(&key, file, size).await?;
        Ok(RemoteObject::new(size, &etag))
    }

    pub async fn download(
        &self,
        path: &RelativePath,
        destination: &Path,
    ) -> Result<RemoteObject, RemoteError> {
        self.download_key(&self.prefix.key_for(path), destination)
            .await
    }

    pub async fn upload_key(&self, key: &str, file: &Path) -> Result<RemoteObject, RemoteError> {
        let size = Self::file_size(file).await?;
        let etag = self.send_file(key, file, size).await?;
        Ok(RemoteObject::new(size, &etag))
    }

    pub fn browser(&self) -> BucketBrowser {
        BucketBrowser::new(self.client.clone(), &self.bucket)
    }

    pub async fn download_key(
        &self,
        key: &str,
        destination: &Path,
    ) -> Result<RemoteObject, RemoteError> {
        let output = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::DOWNLOAD, error))?;
        let size = Self::size_of(output.content_length());
        let remote = RemoteObject::new(size, &EtagText::quoted(output.e_tag().unwrap_or_default()));
        let written = Self::write_body(output.body, destination).await?;
        Self::check_length(destination, written, size)?;
        Ok(remote)
    }

    pub async fn delete(&self, path: &RelativePath) -> Result<(), RemoteError> {
        self.client
            .delete_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::DELETE, error))?;
        Ok(())
    }

    pub async fn copy(&self, from: &RelativePath, to: &RelativePath) -> Result<(), RemoteError> {
        self.client
            .copy_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(to))
            .copy_source(CopySource::text(&self.bucket, &self.prefix.key_for(from)))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::COPY, error))?;
        Ok(())
    }

    pub async fn put_text(&self, path: &RelativePath, text: &str) -> Result<(), RemoteError> {
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .body(ByteStream::from(text.as_bytes().to_vec()))
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::UPLOAD, error))?;
        Ok(())
    }

    pub async fn read_text(&self, path: &RelativePath) -> Result<Option<String>, RemoteError> {
        let result = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(self.prefix.key_for(path))
            .send()
            .await;
        let Some(output) = Self::object_or_missing(result)? else {
            return Ok(None);
        };
        Self::body_text(output).await.map(Some)
    }

    fn object_or_missing(
        result: Result<GetObjectOutput, SdkError<GetObjectError>>,
    ) -> Result<Option<GetObjectOutput>, RemoteError> {
        match result {
            Ok(output) => Ok(Some(output)),
            Err(error) if Self::is_missing_key(&error) => Ok(None),
            Err(error) => Err(RemoteError::request(Self::READ, error)),
        }
    }

    fn is_missing_key(error: &SdkError<GetObjectError>) -> bool {
        error
            .as_service_error()
            .is_some_and(GetObjectError::is_no_such_key)
    }

    async fn body_text(output: GetObjectOutput) -> Result<String, RemoteError> {
        let bytes = output
            .body
            .collect()
            .await
            .map_err(|error| RemoteError::request(Self::READ, error))?
            .into_bytes();
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn read_all_pages(&self, listing: &mut RemoteListing) -> Result<(), RemoteError> {
        let mut pages = self
            .client
            .list_objects_v2()
            .bucket(&self.bucket)
            .prefix(self.prefix.as_str())
            .into_paginator()
            .send();
        while let Some(page) = pages.next().await {
            let page = page.map_err(|error| RemoteError::request(Self::LIST, error))?;
            self.add_objects(listing, page.contents());
        }
        Ok(())
    }

    async fn fill_missing_tags(&self, listing: &mut RemoteListing) -> Result<(), RemoteError> {
        for path in listing.paths_without_tags() {
            let object = self.head(&path).await?;
            listing.replace(path, object);
        }
        Ok(())
    }

    fn add_objects(&self, listing: &mut RemoteListing, objects: &[Object]) {
        for object in objects {
            let key = object.key().unwrap_or_default();
            let remote = RemoteObject::new(
                Self::size_of(object.size()),
                &EtagText::quoted(object.e_tag().unwrap_or_default()),
            );
            listing.add(key, self.prefix.path_for(key), remote);
        }
    }

    fn found_or_missing(
        result: Result<HeadObjectOutput, SdkError<HeadObjectError>>,
    ) -> Result<Option<RemoteObject>, RemoteError> {
        match result {
            Ok(output) => Ok(Some(RemoteObject::new(
                Self::size_of(output.content_length()),
                &EtagText::quoted(output.e_tag().unwrap_or_default()),
            ))),
            Err(error) if Self::is_not_found(&error) => Ok(None),
            Err(error) => Err(RemoteError::request(Self::HEAD, error)),
        }
    }

    fn ready_or_missing(
        result: Result<HeadBucketOutput, SdkError<HeadBucketError>>,
    ) -> Result<BucketState, RemoteError> {
        match result {
            Ok(_) => Ok(BucketState::Ready),
            Err(error) if Self::is_missing_bucket(&error) => Ok(BucketState::Missing),
            Err(error) => Err(RemoteError::request(Self::CHECK, error)),
        }
    }

    fn is_missing_bucket(error: &SdkError<HeadBucketError>) -> bool {
        error
            .as_service_error()
            .is_some_and(HeadBucketError::is_not_found)
    }

    fn bucket_configuration(&self) -> Option<CreateBucketConfiguration> {
        match Self::REGIONS_WITHOUT_LOCATION.contains(&self.region.as_str()) {
            true => None,
            false => Some(
                CreateBucketConfiguration::builder()
                    .location_constraint(BucketLocationConstraint::from(self.region.as_str()))
                    .build(),
            ),
        }
    }

    fn created_or_ours(
        result: Result<CreateBucketOutput, SdkError<CreateBucketError>>,
    ) -> Result<(), RemoteError> {
        match result {
            Ok(_) => Ok(()),
            Err(error) if Self::is_ours_already(&error) => Ok(()),
            Err(error) => Err(RemoteError::request(Self::CREATE, error)),
        }
    }

    fn is_ours_already(error: &SdkError<CreateBucketError>) -> bool {
        error
            .as_service_error()
            .is_some_and(CreateBucketError::is_bucket_already_owned_by_you)
    }

    fn is_not_found(error: &SdkError<HeadObjectError>) -> bool {
        error
            .as_service_error()
            .is_some_and(HeadObjectError::is_not_found)
    }

    async fn send_file(&self, key: &str, file: &Path, size: u64) -> Result<String, RemoteError> {
        match size > self.sizes.multipart_threshold {
            true => {
                MultipartUpload::new(&self.client, &self.bucket, key)
                    .send(file, size, self.sizes.part_size)
                    .await
            }
            false => self.put_whole(key, file).await,
        }
    }

    async fn put_whole(&self, key: &str, file: &Path) -> Result<String, RemoteError> {
        let body = ByteStream::from_path(file)
            .await
            .map_err(|error| RemoteError::body(file, error))?;
        let output = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key)
            .body(body)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::UPLOAD, error))?;
        Ok(EtagText::quoted(output.e_tag().unwrap_or_default()))
    }

    async fn file_size(file: &Path) -> Result<u64, RemoteError> {
        let metadata = tokio::fs::metadata(file)
            .await
            .map_err(|error| RemoteError::io(file, error))?;
        Ok(metadata.len())
    }

    async fn write_body(body: ByteStream, destination: &Path) -> Result<u64, RemoteError> {
        let failed = |error| RemoteError::io(destination, error);
        let mut file = File::create(destination).await.map_err(failed)?;
        let mut reader = body.into_async_read();
        let written = tokio::io::copy(&mut reader, &mut file)
            .await
            .map_err(failed)?;
        file.flush().await.map_err(failed)?;
        file.sync_all().await.map_err(failed)?;
        Ok(written)
    }

    fn check_length(destination: &Path, written: u64, expected: u64) -> Result<(), RemoteError> {
        match written == expected {
            true => Ok(()),
            false => Err(RemoteError::ShortDownload {
                path: destination.to_path_buf(),
                written,
                expected,
            }),
        }
    }

    fn size_of(length: Option<i64>) -> u64 {
        u64::try_from(length.unwrap_or_default()).unwrap_or_default()
    }
}
