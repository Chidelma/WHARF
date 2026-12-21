use aws_sdk_s3::Client;
use aws_sdk_s3::error::SdkError;
use aws_sdk_s3::operation::head_object::HeadObjectError;
use aws_sdk_s3::operation::list_objects_v2::ListObjectsV2Output;
use aws_sdk_s3::types::{CommonPrefix, Object};

use crate::{RemoteBody, RemoteEntry, RemoteError, RemoteFile, RemoteFolder};

#[derive(Debug, Clone)]
pub struct BucketBrowser {
    client: Client,
    bucket: String,
}

impl BucketBrowser {
    const SEPARATOR: &'static str = "/";
    const LIST: &'static str = "list the bucket";
    const HEAD: &'static str = "describe an object";
    const READ: &'static str = "read an object";

    pub fn new(client: Client, bucket: &str) -> Self {
        Self {
            client,
            bucket: bucket.to_string(),
        }
    }

    pub async fn folder(&self, path: &str, most: usize) -> Result<RemoteFolder, RemoteError> {
        let prefix = Self::prefix_of(path);
        let mut folder = RemoteFolder::default();
        let mut token: Option<String> = None;
        loop {
            let page = self.page(&prefix, Some(Self::SEPARATOR), token).await?;
            Self::add_page(&mut folder, &prefix, &page);
            token = page.next_continuation_token().map(String::from);
            if token.is_none() || folder.entries.len() >= most {
                folder.truncated = token.is_some();
                folder.entries.truncate(most);
                return Ok(folder);
            }
        }
    }

    pub async fn files_under(
        &self,
        path: &str,
        most: usize,
    ) -> Result<Vec<RemoteFile>, RemoteError> {
        let prefix = Self::prefix_of(path);
        let mut files = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let page = self.page(&prefix, None, token).await?;
            files.extend(page.contents().iter().filter_map(Self::file_of));
            token = page.next_continuation_token().map(String::from);
            if token.is_none() || files.len() >= most {
                files.truncate(most);
                return Ok(files);
            }
        }
    }

    pub async fn size_of(&self, key: &str) -> Result<Option<u64>, RemoteError> {
        let result = self
            .client
            .head_object()
            .bucket(&self.bucket)
            .key(key)
            .send()
            .await;
        Self::found_size(result)
    }

    pub async fn has_folder(&self, path: &str) -> Result<bool, RemoteError> {
        let page = self
            .page(&Self::prefix_of(path), Some(Self::SEPARATOR), None)
            .await?;
        Ok(page.key_count().unwrap_or_default() > 0)
    }

    pub async fn open(&self, key: &str, range: Option<String>) -> Result<RemoteBody, RemoteError> {
        let output = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .set_range(range)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::READ, error))?;
        Ok(RemoteBody {
            length: output.content_length().unwrap_or_default().max(0) as u64,
            content_range: output.content_range().map(String::from),
            body: output.body,
        })
    }

    async fn page(
        &self,
        prefix: &str,
        delimiter: Option<&str>,
        token: Option<String>,
    ) -> Result<ListObjectsV2Output, RemoteError> {
        self.client
            .list_objects_v2()
            .bucket(&self.bucket)
            .prefix(prefix)
            .set_delimiter(delimiter.map(String::from))
            .set_continuation_token(token)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::LIST, error))
    }

    fn add_page(folder: &mut RemoteFolder, prefix: &str, page: &ListObjectsV2Output) {
        let folders = page
            .common_prefixes()
            .iter()
            .filter_map(|common| Self::folder_of(common, prefix));
        let files = page
            .contents()
            .iter()
            .filter_map(|object| Self::entry_of(object, prefix));
        folder.entries.extend(folders.chain(files));
    }

    fn folder_of(common: &CommonPrefix, prefix: &str) -> Option<RemoteEntry> {
        let name = common
            .prefix()?
            .strip_prefix(prefix)?
            .trim_end_matches(Self::SEPARATOR);
        (!name.is_empty()).then(|| RemoteEntry {
            name: name.to_string(),
            folder: true,
            size: 0,
            modified_seconds: None,
        })
    }

    fn entry_of(object: &Object, prefix: &str) -> Option<RemoteEntry> {
        let name = object.key()?.strip_prefix(prefix)?;
        (!name.is_empty()).then(|| RemoteEntry {
            name: name.to_string(),
            folder: false,
            size: object.size().unwrap_or_default().max(0) as u64,
            modified_seconds: object.last_modified().map(|time| time.secs().max(0) as u64),
        })
    }

    fn file_of(object: &Object) -> Option<RemoteFile> {
        let key = object.key()?;
        (!key.ends_with(Self::SEPARATOR)).then(|| RemoteFile {
            key: key.to_string(),
            size: object.size().unwrap_or_default().max(0) as u64,
        })
    }

    fn found_size(
        result: Result<
            aws_sdk_s3::operation::head_object::HeadObjectOutput,
            SdkError<HeadObjectError>,
        >,
    ) -> Result<Option<u64>, RemoteError> {
        match result {
            Ok(output) => Ok(Some(
                output.content_length().unwrap_or_default().max(0) as u64
            )),
            Err(error) if Self::is_not_found(&error) => Ok(None),
            Err(error) => Err(RemoteError::request(Self::HEAD, error)),
        }
    }

    fn is_not_found(error: &SdkError<HeadObjectError>) -> bool {
        error
            .as_service_error()
            .is_some_and(HeadObjectError::is_not_found)
    }

    fn prefix_of(path: &str) -> String {
        match path.is_empty() {
            true => String::new(),
            false => format!(
                "{}{}",
                path.trim_end_matches(Self::SEPARATOR),
                Self::SEPARATOR
            ),
        }
    }
}
