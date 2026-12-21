use std::path::Path;

use aws_sdk_s3::Client;
use aws_sdk_s3::primitives::{ByteStream, Length};
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart};

use crate::{EtagText, FilePart, PartPlan, RemoteError};

pub struct MultipartUpload<'a> {
    client: &'a Client,
    bucket: &'a str,
    key: &'a str,
}

impl<'a> MultipartUpload<'a> {
    const START: &'static str = "start a multipart upload";
    const PART: &'static str = "store an upload part";
    const FINISH: &'static str = "finish a multipart upload";
    const UPLOAD_ID: &'static str = "an upload id";

    pub fn new(client: &'a Client, bucket: &'a str, key: &'a str) -> Self {
        Self {
            client,
            bucket,
            key,
        }
    }

    pub async fn send(
        &self,
        file: &Path,
        size: u64,
        smallest_part: u64,
    ) -> Result<String, RemoteError> {
        let upload_id = self.start().await?;
        let plan = PartPlan::for_file(size, smallest_part);
        let result = self.send_parts_and_finish(&upload_id, file, &plan).await;
        self.abort_after_error(&upload_id, result).await
    }

    async fn start(&self) -> Result<String, RemoteError> {
        let output = self
            .client
            .create_multipart_upload()
            .bucket(self.bucket)
            .key(self.key)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::START, error))?;
        output
            .upload_id()
            .map(str::to_string)
            .ok_or(RemoteError::MissingField(Self::UPLOAD_ID))
    }

    async fn send_parts_and_finish(
        &self,
        upload_id: &str,
        file: &Path,
        plan: &[FilePart],
    ) -> Result<String, RemoteError> {
        let parts = self.send_parts(upload_id, file, plan).await?;
        self.finish(upload_id, parts).await
    }

    async fn send_parts(
        &self,
        upload_id: &str,
        file: &Path,
        plan: &[FilePart],
    ) -> Result<Vec<CompletedPart>, RemoteError> {
        let mut parts = Vec::with_capacity(plan.len());
        for part in plan {
            parts.push(self.send_part(upload_id, file, part).await?);
        }
        Ok(parts)
    }

    async fn send_part(
        &self,
        upload_id: &str,
        file: &Path,
        part: &FilePart,
    ) -> Result<CompletedPart, RemoteError> {
        let body = ByteStream::read_from()
            .path(file)
            .offset(part.offset)
            .length(Length::Exact(part.length))
            .build()
            .await
            .map_err(|error| RemoteError::body(file, error))?;
        let output = self
            .client
            .upload_part()
            .bucket(self.bucket)
            .key(self.key)
            .upload_id(upload_id)
            .part_number(part.number)
            .body(body)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::PART, error))?;
        Ok(CompletedPart::builder()
            .part_number(part.number)
            .set_e_tag(output.e_tag().map(str::to_string))
            .build())
    }

    async fn finish(
        &self,
        upload_id: &str,
        parts: Vec<CompletedPart>,
    ) -> Result<String, RemoteError> {
        let upload = CompletedMultipartUpload::builder()
            .set_parts(Some(parts))
            .build();
        let output = self
            .client
            .complete_multipart_upload()
            .bucket(self.bucket)
            .key(self.key)
            .upload_id(upload_id)
            .multipart_upload(upload)
            .send()
            .await
            .map_err(|error| RemoteError::request(Self::FINISH, error))?;
        Ok(EtagText::quoted(output.e_tag().unwrap_or_default()))
    }

    async fn abort_after_error(
        &self,
        upload_id: &str,
        result: Result<String, RemoteError>,
    ) -> Result<String, RemoteError> {
        match result {
            Ok(etag) => Ok(etag),
            Err(error) => {
                self.abort(upload_id).await;
                Err(error)
            }
        }
    }

    async fn abort(&self, upload_id: &str) {
        let cleanup = self
            .client
            .abort_multipart_upload()
            .bucket(self.bucket)
            .key(self.key)
            .upload_id(upload_id)
            .send()
            .await;
        drop(cleanup);
    }
}
