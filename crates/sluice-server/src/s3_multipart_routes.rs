use std::path::PathBuf;

use axum::response::Response;
use sluice_files::DriveRoot;

use crate::{
    Clock, CompleteRequest, CopySource, MultipartStore, ObjectCall, PartId, PutDetails, S3Answers,
    S3Blocking, S3Body, S3Error, S3Key, S3Meta, S3WriteRoutes, UploadInfo,
};

pub struct S3MultipartRoutes;

type Answer = Result<Response, S3Error>;

impl S3MultipartRoutes {
    const UPLOADS: &'static str = "uploads";
    const UPLOAD_ID: &'static str = "uploadId";
    const PART_NUMBER: &'static str = "partNumber";
    const STARTED: &'static str = "InitiateMultipartUploadResult";
    const COMPLETED: &'static str = "CompleteMultipartUploadResult";
    const PART_COPIED: &'static str = "CopyPartResult";

    pub async fn post(call: ObjectCall) -> Answer {
        match (call.has(Self::UPLOADS), call.has(Self::UPLOAD_ID)) {
            (true, _) => Self::start(call).await,
            (false, true) => Self::complete(call).await,
            (false, false) => Err(S3Error::NotImplemented),
        }
    }

    pub async fn part(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let part = Self::part_id(&call)?;
        Self::check_upload(&root, &part.upload, &call.key)?;
        match call.headers().contains_key(CopySource::HEADER) {
            true => Self::copy_part(call, root, part).await,
            false => Self::send_part(call, root, part).await,
        }
    }

    pub async fn abort(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        let upload = call.text(Self::UPLOAD_ID);
        Self::check_upload(&root, &upload, &call.key)?;
        S3Blocking::run(move || MultipartStore::open(&root).abort(&upload)).await?;
        Ok(S3Answers::no_content())
    }

    async fn start(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        S3Key::parse(&call.key)?;
        let info = UploadInfo {
            key: call.key.clone(),
            meta: S3Meta::from_headers(call.headers())?,
            started: Clock::now_seconds(),
        };
        let id = S3Blocking::run(move || MultipartStore::open(&root).create(&info)).await?;
        let fields = [
            ("Bucket", call.bucket.as_str()),
            ("Key", call.key.as_str()),
            ("UploadId", id.as_str()),
        ];
        Ok(S3Answers::fields(Self::STARTED, &fields))
    }

    async fn send_part(call: ObjectCall, root: DriveRoot, part: PartId) -> Answer {
        let details = PutDetails::of(call.headers())?;
        let store = MultipartStore::open(&root);
        let file = store.part_file(&part)?;
        let file = S3Body::receive(file, &details, call.into_body()).await?;
        let etag =
            S3Blocking::run(move || MultipartStore::open(&root).save_part(&part, file, &details))
                .await?;
        Ok(S3Answers::with_etag(&etag))
    }

    async fn copy_part(call: ObjectCall, root: DriveRoot, part: PartId) -> Answer {
        let source: PathBuf = S3WriteRoutes::source_of(&call)?;
        let range = CopySource::range_of(call.headers())?;
        let details = PutDetails::default();
        let etag = S3Blocking::run(move || {
            let store = MultipartStore::open(&root);
            let file = store.copy_part(&source, range, store.part_file(&part)?)?;
            store.save_part(&part, file, &details)
        })
        .await?;
        Ok(S3Answers::copied(
            Self::PART_COPIED,
            &etag,
            std::time::SystemTime::now(),
        ))
    }

    async fn complete(call: ObjectCall) -> Answer {
        let root = call.writable_root()?;
        call.end_lost_shares().await?;
        let upload = call.text(Self::UPLOAD_ID);
        Self::check_upload(&root, &upload, &call.key)?;
        let (bucket, key) = (call.bucket.clone(), call.key.clone());
        let request = CompleteRequest::parse(&ObjectCall::xml_text(call.into_body()).await?)?;
        let now = Clock::now_seconds();
        let (_, record) = S3Blocking::run(move || {
            MultipartStore::open(&root).complete(&upload, &request.parts, now)
        })
        .await?;
        let location = format!("/{bucket}/{key}");
        let fields = [
            ("Location", location.as_str()),
            ("Bucket", bucket.as_str()),
            ("Key", key.as_str()),
            ("ETag", record.etag.as_str()),
        ];
        Ok(S3Answers::fields(Self::COMPLETED, &fields))
    }

    fn part_id(call: &ObjectCall) -> Result<PartId, S3Error> {
        let number = call
            .text(Self::PART_NUMBER)
            .parse()
            .map_err(|_| S3Error::InvalidArgument(String::from("Part number must be a number.")))?;
        Ok(PartId {
            upload: call.text(Self::UPLOAD_ID),
            number,
        })
    }

    fn check_upload(root: &DriveRoot, upload: &str, key: &str) -> Result<(), S3Error> {
        let info = MultipartStore::open(root).info(upload)?;
        match info.key == key {
            true => Ok(()),
            false => Err(S3Error::NoSuchUpload),
        }
    }
}
